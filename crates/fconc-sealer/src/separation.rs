//! Whether a client works under another OS user than the sealer, measured with std only (plan §44.7).
//!
//! The sealer names a file and its content; the client creates that file in a shared folder; the sealer opens it once
//! and reads its content, links, permissions and owner from that one handle. Only a plain file with one link, which
//! nobody but its owner may write, with the right content and another owner, shows a second user. The sealer's own
//! secrets must be its own and closed to everybody else. Every other finding means `absent`.
//!
//! This cannot see a person who uses both accounts, an administrator, or access that an ACL grants.

use crate::{SealerError, verify_secret_dir_permissions, verify_secret_file_permissions};
use fconc_core::blake3::hash_domain;
use fconc_core::refusal::RefusalCode;
use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{ErrorKind, Read};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How long a client has to answer a challenge.
pub const CHALLENGE_LIFE: Duration = Duration::from_secs(30);
/// Challenges kept at once. A new one replaces the oldest.
const CHALLENGES: usize = 64;

/// What the sealer found when it looked whether a client is another user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Separation {
    /// Another user created the file, and only the sealer's user can read the secrets.
    Separated,
    /// The request names no challenge.
    NoProof,
    /// The challenge is unknown, used or too old.
    UnknownChallenge,
    /// The client created no file.
    NoFile,
    /// The name is a link, a folder or a device, or the sealer may not read it.
    NotPlainFile,
    /// The file has a second link, or others than its owner may write it, so its owner need not be its author.
    SharedFile,
    /// The file holds something else.
    WrongContent,
    /// The client is the sealer's own user, who can read the secrets.
    SameUser,
    /// The client is the administrator, who can read every file.
    Administrator,
    /// The secret folder or the key is not the sealer's own, or others may enter it.
    SecretsExposed,
    /// This system's flags for opening a file without following a link are not known here.
    Unsupported,
}

impl Separation {
    const ALL: [(Self, &'static str); 11] = [
        (Self::Separated, "separated"),
        (Self::NoProof, "no-proof"),
        (Self::UnknownChallenge, "unknown-challenge"),
        (Self::NoFile, "no-file"),
        (Self::NotPlainFile, "not-a-plain-file"),
        (Self::SharedFile, "shared-file"),
        (Self::WrongContent, "wrong-content"),
        (Self::SameUser, "same-user"),
        (Self::Administrator, "administrator"),
        (Self::SecretsExposed, "secrets-exposed"),
        (Self::Unsupported, "unsupported-system"),
    ];

    /// `separated` or `absent`, as `fconc doctor` prints it.
    #[must_use]
    pub const fn status(self) -> &'static str {
        if matches!(self, Self::Separated) { "separated" } else { "absent" }
    }

    /// The finding in one word.
    #[must_use]
    pub fn word(self) -> &'static str {
        Self::ALL.iter().find(|(found, _)| *found == self).map_or("absent", |(_, word)| word)
    }

    /// Reads [`word`](Self::word) back.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.iter().find(|(_, known)| *known == word).map(|(found, _)| *found)
    }
}

/// What a client is asked to do: create `file` in the shared folder, holding `content`, then send `token`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Challenge {
    /// The file's name.
    pub file: String,
    /// What it must hold; one line end may follow.
    pub content: String,
    /// Names this challenge in one later request. It is never in the file, so who reads the file cannot use it.
    pub token: String,
}

/// The open challenges, and where the sealer looks for their answers.
#[derive(Debug)]
pub(crate) struct Proofs {
    secret_dir: PathBuf,
    drop_dir: PathBuf,
    own_uid: u32,
    open: Vec<(Challenge, Instant)>,
}

impl Proofs {
    /// Learns the sealer's own user, checks that the secret folder is that user's, and makes the shared folder.
    pub(crate) fn new(secret_dir: &Path, drop_dir: &Path) -> Result<Self, SealerError> {
        let refused = |why: String| SealerError::refused(RefusalCode::SealedTruthOutsideSealer, why);
        verify_secret_dir_permissions(secret_dir)?;
        let own_uid = own_uid(secret_dir).map_err(|e| refused(format!("cannot write in {secret_dir:?}: {e}")))?;
        if fs::symlink_metadata(secret_dir).map_or(true, |meta| meta.uid() != own_uid) {
            return Err(refused(format!("secret directory {secret_dir:?} belongs to another user")));
        }
        match fs::create_dir(drop_dir) {
            // The group may add files; only a file's owner may remove or rename it (the sticky bit).
            Ok(()) => fs::set_permissions(drop_dir, Permissions::from_mode(0o1770))
                .map_err(|e| refused(format!("cannot share {drop_dir:?}: {e}")))?,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(refused(format!("cannot create {drop_dir:?}: {e}"))),
        }
        if !fs::symlink_metadata(drop_dir).is_ok_and(|meta| meta.is_dir()) {
            return Err(refused(format!("{drop_dir:?} is not a folder")));
        }
        Ok(Self { secret_dir: secret_dir.to_owned(), drop_dir: drop_dir.to_owned(), own_uid, open: Vec::new() })
    }

    /// Asks for a new file.
    pub(crate) fn challenge(&mut self) -> std::io::Result<Challenge> {
        let mut seed = [0u8; 32];
        File::open("/dev/urandom")?.read_exact(&mut seed)?;
        let part = |name: &str| hash_domain(&format!("org.frankenconcrete.sealer.challenge.{name}.v1"), &seed).to_hex();
        let file = format!("proof-{}", &part("file")[..32]);
        let made = Challenge { file, content: part("content"), token: part("token") };
        self.open.retain(|(_, until)| *until > Instant::now());
        if self.open.len() >= CHALLENGES {
            self.open.remove(0);
        }
        self.open.push((made.clone(), Instant::now() + CHALLENGE_LIFE));
        Ok(made)
    }

    /// Looks at the answer to the challenge that `token` names. A challenge serves once, whatever is found.
    pub(crate) fn measure(&mut self, token: Option<&str>) -> Separation {
        let Some(token) = token else { return Separation::NoProof };
        self.open.retain(|(_, until)| *until > Instant::now());
        let Some(at) = self.open.iter().position(|(c, _)| c.token == token) else {
            return Separation::UnknownChallenge;
        };
        let (challenge, _) = self.open.remove(at);
        let path = self.drop_dir.join(&challenge.file);
        let found = look(&path, &challenge.content, self.own_uid);
        // The client removes its own file too; a second attempt that finds nothing is no failure.
        let _ = fs::remove_file(&path);
        if found == Separation::Separated && !secrets_are_private(&self.secret_dir, self.own_uid) {
            return Separation::SecretsExposed;
        }
        found
    }
}

/// This process's user, read from a file it creates: std has no call for it.
fn own_uid(secret_dir: &Path) -> std::io::Result<u32> {
    let path = secret_dir.join("owner-probe");
    match fs::remove_file(&path) {
        Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    let uid = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&path)?.metadata()?.uid();
    fs::remove_file(&path)?;
    Ok(uid)
}

/// Whether the secret folder and the key in it are still `own_uid`'s and closed to everybody else.
fn secrets_are_private(secret_dir: &Path, own_uid: u32) -> bool {
    let key = secret_dir.join("sealer.key");
    let own = |path: &Path| fs::symlink_metadata(path).is_ok_and(|meta| meta.uid() == own_uid);
    let one_link = fs::symlink_metadata(&key).is_ok_and(|meta| meta.nlink() == 1);
    verify_secret_dir_permissions(secret_dir).is_ok()
        && verify_secret_file_permissions(&key).is_ok()
        && own(secret_dir)
        && own(&key)
        && one_link
}

/// `O_NONBLOCK | O_NOFOLLOW`: a pipe must not hold the sealer, and a link must not be followed. std lends no names
/// for these numbers, so they are given for the systems the sealer is built for and nowhere else.
const OPEN_FLAGS: Option<i32> = if cfg!(target_os = "macos") {
    Some(0x0004 | 0x0100)
} else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
    Some(0o4_000 | 0o400_000)
} else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
    Some(0o4_000 | 0o100_000)
} else {
    None
};

/// Opens `path` once and judges what that handle shows.
fn look(path: &Path, content: &str, own_uid: u32) -> Separation {
    let Some(flags) = OPEN_FLAGS else { return Separation::Unsupported };
    let file = match OpenOptions::new().read(true).custom_flags(flags).open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::NotFound => return Separation::NoFile,
        Err(_) => return Separation::NotPlainFile,
    };
    let Ok(meta) = file.metadata() else { return Separation::NotPlainFile };
    if !meta.is_file() {
        return Separation::NotPlainFile;
    }
    if meta.nlink() != 1 || meta.mode() & 0o022 != 0 {
        return Separation::SharedFile;
    }
    let mut held = Vec::new();
    if file.take(content.len() as u64 + 2).read_to_end(&mut held).is_err() {
        return Separation::NotPlainFile;
    }
    if held.strip_suffix(b"\n").unwrap_or(&held) != content.as_bytes() {
        return Separation::WrongContent;
    }
    match meta.uid() {
        0 => Separation::Administrator,
        uid if uid == own_uid => Separation::SameUser,
        _ => Separation::Separated,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{DirBuilderExt, symlink};

    struct Folder(PathBuf);

    impl Folder {
        fn new(label: &str) -> Self {
            let path = std::env::temp_dir().join(format!("fconc-separation-{label}-{}", std::process::id()));
            fs::DirBuilder::new().mode(0o700).create(&path).unwrap();
            fs::DirBuilder::new().mode(0o700).create(path.join("secret")).unwrap();
            let key = path.join("secret/sealer.key");
            fs::write(&key, b"for this test only").unwrap();
            fs::set_permissions(&key, Permissions::from_mode(0o600)).unwrap();
            Self(path)
        }

        fn proofs(&self) -> Proofs {
            Proofs::new(&self.0.join("secret"), &self.0.join("drop")).unwrap()
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Puts a file with `content` and exactly `mode` at `path`.
    fn put(path: &Path, content: &str, mode: u32) {
        fs::write(path, content).unwrap();
        fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
    }

    /// What this process, which is the sealer's own user, is found to be.
    fn oneself(own_uid: u32) -> Separation {
        if own_uid == 0 { Separation::Administrator } else { Separation::SameUser }
    }

    #[test]
    fn a_correct_answer_by_the_sealers_own_user_is_absent_and_serves_once() {
        let folder = Folder::new("same");
        let mut proofs = folder.proofs();
        let asked = proofs.challenge().unwrap();
        let path = folder.0.join("drop").join(&asked.file);
        put(&path, &asked.content, 0o644);
        assert_eq!(proofs.measure(Some(&asked.token)), oneself(proofs.own_uid));
        assert!(!path.exists(), "the sealer clears the file away");
        put(&path, &asked.content, 0o644);
        assert_eq!(proofs.measure(Some(&asked.token)), Separation::UnknownChallenge, "a used challenge");
        assert_eq!(proofs.measure(None), Separation::NoProof);
        let next = proofs.challenge().unwrap();
        assert_ne!((&next.file, &next.content, &next.token), (&asked.file, &asked.content, &asked.token));
        assert_eq!(proofs.measure(Some(&next.content)), Separation::UnknownChallenge, "the content is not the token");
        assert_eq!(proofs.measure(Some(&next.token)), Separation::NoFile);
    }

    #[test]
    fn a_challenge_that_is_too_old_or_pushed_out_serves_nobody() {
        let folder = Folder::new("old");
        let mut proofs = folder.proofs();
        let old = proofs.challenge().unwrap();
        proofs.open[0].1 = Instant::now();
        assert_eq!(proofs.measure(Some(&old.token)), Separation::UnknownChallenge);
        let first = proofs.challenge().unwrap();
        for _ in 0..CHALLENGES {
            proofs.challenge().unwrap();
        }
        assert_eq!(proofs.open.len(), CHALLENGES);
        assert_eq!(proofs.measure(Some(&first.token)), Separation::UnknownChallenge);
    }

    /// Each answer is right but for one thing. The owner is made to differ, so nothing else refuses it.
    #[test]
    fn a_link_a_pipe_a_shared_file_or_other_words_are_absent_whoever_owns_them() {
        let folder = Folder::new("answers");
        let own = folder.proofs().own_uid;
        let other = own + 1;
        let (real, at) = (folder.0.join("real"), folder.0.join("answer"));
        let clear = || {
            let _ = fs::remove_file(&at);
        };

        put(&real, "words", 0o644);
        symlink(&real, &at).unwrap();
        assert_eq!(look(&at, "words", other), Separation::NotPlainFile, "a symbolic link");
        clear();
        fs::hard_link(&real, &at).unwrap();
        assert_eq!(look(&at, "words", other), Separation::SharedFile, "a hard link");
        clear();
        assert!(std::process::Command::new("mkfifo").arg(&at).status().unwrap().success());
        assert_eq!(look(&at, "words", other), Separation::NotPlainFile, "a pipe, which must not block");
        clear();
        fs::create_dir(&at).unwrap();
        assert_eq!(look(&at, "words", other), Separation::NotPlainFile, "a folder");
        fs::remove_dir(&at).unwrap();
        for mode in [0o666, 0o664, 0o646] {
            put(&at, "words", mode);
            assert_eq!(look(&at, "words", other), Separation::SharedFile, "{mode:o}");
        }
        for wrong in ["", "word", "words ", "words\n\n", "wordswords"] {
            put(&at, wrong, 0o644);
            assert_eq!(look(&at, "words", other), Separation::WrongContent, "{wrong:?}");
        }
        for right in ["words", "words\n"] {
            put(&at, right, 0o644);
            let expected = if own == 0 { Separation::Administrator } else { Separation::Separated };
            assert_eq!(look(&at, "words", other), expected, "{right:?}");
            assert_eq!(look(&at, "words", own), oneself(own), "{right:?}");
        }
    }

    /// A file that really has another owner: the system's list of hosts, which is the administrator's.
    #[test]
    fn the_administrators_file_is_never_taken_for_a_second_user() {
        let hosts = Path::new("/etc/hosts");
        let Ok(content) = fs::read_to_string(hosts) else { return };
        let meta = fs::symlink_metadata(hosts).unwrap();
        if meta.uid() == 0 && meta.is_file() && meta.nlink() == 1 && meta.mode() & 0o022 == 0 {
            let words = content.strip_suffix('\n').unwrap_or(&content);
            assert_eq!(look(hosts, words, 12_345), Separation::Administrator);
        }
    }

    #[test]
    fn secrets_that_others_may_read_or_that_have_a_second_name_are_exposed() {
        let folder = Folder::new("secrets");
        let own = folder.proofs().own_uid;
        let secret = folder.0.join("secret");
        let key = secret.join("sealer.key");
        assert!(secrets_are_private(&secret, own));
        assert!(!secrets_are_private(&secret, own + 1), "another user's folder");
        fs::set_permissions(&key, Permissions::from_mode(0o640)).unwrap();
        assert!(!secrets_are_private(&secret, own), "a key the group may read");
        fs::set_permissions(&key, Permissions::from_mode(0o600)).unwrap();
        fs::set_permissions(&secret, Permissions::from_mode(0o710)).unwrap();
        assert!(!secrets_are_private(&secret, own), "a folder the group may enter");
        assert!(Proofs::new(&secret, &folder.0.join("drop")).is_err());
        fs::set_permissions(&secret, Permissions::from_mode(0o700)).unwrap();
        fs::hard_link(&key, folder.0.join("copy")).unwrap();
        assert!(!secrets_are_private(&secret, own), "a key with a second name");
        fs::remove_file(folder.0.join("copy")).unwrap();
        assert!(secrets_are_private(&secret, own));
    }

    #[test]
    fn every_finding_has_its_own_word() {
        for (found, word) in Separation::ALL {
            assert_eq!((found.word(), Separation::from_word(word)), (word, Some(found)));
            assert_eq!(found.status() == "separated", found == Separation::Separated);
        }
        assert_eq!(Separation::from_word("absent"), None);
    }
}
