//! Append-only mass-first load events (`FMT-LOADEV-1`) and delivery tickets (`FMT-TICKET-1`; plan §9.5).
//!
//! Conduct types live in `fconc_core::conduct`, so `fconc-wire::records` encodes and decodes load streams
//! and ticket revisions without depending on `fconc-world`.

use crate::Json;
use crate::decode::{WireDecodeError, parse_exact_i64, parse_exact_i128, parse_exact_u16, parse_exact_u32, parse_strict_json};
use crate::exchange::ExactInt;
use fconc_core::blake3::ContentHash;
use fconc_core::conduct::DischargeTerm;
use fconc_core::ids::{BatchId, DriverId, LoadId, LotId, MixVersionId, OrderId, PlantId, SampleId, TicketId, TruckId};
use fconc_core::time::ConcreteTime;
use fconc_core::units::{Mass, MoistureState, Quantity, Volume};

/// Reason a concrete load was rejected on site (P3B §19.12; carried by `FMT-LOADEV-1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RejectReason {
    /// Elapsed age or drum revolutions exceeded the governing discharge term.
    PastDischargeLimit,
    /// Fresh concrete temperature outside specification.
    TemperatureOutOfSpec,
    /// Slump or spread outside tolerance.
    SlumpOutOfSpec,
    /// Air content outside tolerance.
    AirOutOfSpec,
    /// Required delivery ticket field missing or deficient.
    TicketDeficient,
}

impl RejectReason {
    /// Canonical wire name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PastDischargeLimit => "PastDischargeLimit",
            Self::TemperatureOutOfSpec => "TemperatureOutOfSpec",
            Self::SlumpOutOfSpec => "SlumpOutOfSpec",
            Self::AirOutOfSpec => "AirOutOfSpec",
            Self::TicketDeficient => "TicketDeficient",
        }
    }
}

/// Reason returned concrete came back to a plant (`FMT-LOADEV-1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReturnReason {
    /// Jobsite over-ordered.
    OverOrder,
    /// Site cancelled or delayed beyond workability window.
    SiteDelay,
    /// Rejected on quality grounds.
    Rejected(RejectReason),
}

/// Physical disposition of returned concrete (`FMT-LOADEV-1`; distinct from gym/acceptance dispositions).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReturnDisposition {
    /// Cast into precast blocks.
    CastBlocks,
    /// Reclaimed through washout/aggregate separator.
    Reclaimed,
    /// Crushed after hardening as recycled aggregate.
    CrushedRecycled,
    /// Disposed to landfill/pit.
    Disposed,
}

/// Fresh concrete site test kinds recorded on `FMT-TICKET-1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FreshProperty {
    /// ASTM C143 slump.
    Slump,
    /// ASTM C1611 slump flow / spread.
    Spread,
    /// Air content.
    Air,
    /// Fresh concrete temperature.
    Temperature,
    /// Unit weight / density.
    Density,
}

/// Append-only mass-first load event stream (`FMT-LOADEV-1`, plan §9.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadEvent {
    /// Order entered or revised.
    Ordered {
        /// Order id.
        order: OrderId,
        /// Revision number.
        rev: u16,
    },
    /// Load allocated to plant, truck, and driver.
    Allocated {
        /// Batch plant.
        plant: PlantId,
        /// Mixer truck.
        truck: TruckId,
        /// Assigned driver.
        driver: DriverId,
    },
    /// Material batched; first cement-water contact is anchored here.
    Batched {
        /// Batch id.
        batch: BatchId,
        /// Component masses with explicit moisture states.
        components: Vec<(LotId, Quantity<Mass>, MoistureState)>,
        /// Scale identifier.
        scale_id: String,
        /// First cement-water contact instant.
        first_contact: ConcreteTime,
    },
    /// Ticket issued with explicit discharge terms (never defaulted).
    Ticketed {
        /// Ticket id.
        ticket: TicketId,
        /// Ticket revision.
        rev: u16,
        /// Content-addressed mix version.
        mix_version: MixVersionId,
        /// Governing explicit discharge term.
        discharge: DischargeTerm,
    },
    /// Truck departed plant.
    Departed,
    /// Truck arrived on jobsite.
    Arrived,
    /// Pour/discharge started.
    PourStarted,
    /// Water added with exact mass and authorization initials.
    WaterAdded {
        /// Exact mass of added water.
        mass: Quantity<Mass>,
        /// Optional principal identifier.
        by: Option<String>,
        /// Optional operator/inspector initials.
        initials: Option<String>,
    },
    /// Fresh sample taken.
    Sampled {
        /// Sample id.
        sample: SampleId,
    },
    /// Load discharged (derived volume).
    Discharged {
        /// Ticketed volume.
        ticketed: Quantity<Volume>,
    },
    /// Load rejected on site.
    Rejected {
        /// Structured rejection reason.
        reason: RejectReason,
    },
    /// Concrete returned to plant with exact mass and physical disposition.
    Returned {
        /// Returned mass.
        mass: Quantity<Mass>,
        /// Why it returned.
        reason: ReturnReason,
        /// Physical disposition.
        disposition: ReturnDisposition,
    },
    /// Load split into child loads inheriting `first_contact`.
    Split {
        /// Child load ids.
        children: Vec<LoadId>,
    },
    /// Drum washed out.
    Washed,
}

impl LoadEvent {
    /// Canonical event tag name.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Ordered { .. } => "Ordered",
            Self::Allocated { .. } => "Allocated",
            Self::Batched { .. } => "Batched",
            Self::Ticketed { .. } => "Ticketed",
            Self::Departed => "Departed",
            Self::Arrived => "Arrived",
            Self::PourStarted => "PourStarted",
            Self::WaterAdded { .. } => "WaterAdded",
            Self::Sampled { .. } => "Sampled",
            Self::Discharged { .. } => "Discharged",
            Self::Rejected { .. } => "Rejected",
            Self::Returned { .. } => "Returned",
            Self::Split { .. } => "Split",
            Self::Washed => "Washed",
        }
    }
}

/// Delivery ticket projection with revisions and load genealogy (`FMT-TICKET-1`, plan §9.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeliveryTicket {
    /// Ticket identifier string (`ticket:<hex>`).
    pub ticket_id: String,
    /// Monotonic ticket revision.
    pub rev: u16,
    /// Prior ticket digest superseded by this revision, if any.
    pub supersedes: Option<ContentHash>,
    /// Ordered load genealogy chain (root load first).
    pub load_genealogy: Vec<String>,
    /// Exact batched concrete mass in µg.
    pub mass_ug: i128,
    /// First cement-water contact instant (µs).
    pub first_contact_us: i64,
    /// Optional departure instant (µs).
    pub departed_us: Option<i64>,
    /// Optional arrival instant (µs).
    pub arrived_us: Option<i64>,
    /// Optional discharge completion instant (µs).
    pub discharged_us: Option<i64>,
    /// Cumulative drum revolutions at ticket issue/discharge.
    pub revolutions: u32,
    /// Optional external e-ticket reference.
    pub e_ticket_ref: Option<String>,
    /// Digest of the source payload.
    pub source_digest: ContentHash,
}

impl DeliveryTicket {
    /// Encodes as canonical `FMT-TICKET-1` JSON with exact integers as decimal strings.
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("schema", Json::str("FMT-TICKET-1")),
            ("ticket_id", Json::str(&self.ticket_id)),
            ("rev", ExactInt(i128::from(self.rev)).to_json()),
            ("supersedes", self.supersedes.map_or(Json::Null, |h| Json::str(&h.to_hex()))),
            ("load_genealogy", Json::Arr(self.load_genealogy.iter().map(|s| Json::str(s)).collect())),
            ("mass_ug", ExactInt(self.mass_ug).to_json()),
            ("first_contact_us", ExactInt(i128::from(self.first_contact_us)).to_json()),
            ("departed_us", self.departed_us.map_or(Json::Null, |t| ExactInt(i128::from(t)).to_json())),
            ("arrived_us", self.arrived_us.map_or(Json::Null, |t| ExactInt(i128::from(t)).to_json())),
            ("discharged_us", self.discharged_us.map_or(Json::Null, |t| ExactInt(i128::from(t)).to_json())),
            ("revolutions", ExactInt(i128::from(self.revolutions)).to_json()),
            ("e_ticket_ref", self.e_ticket_ref.as_deref().map_or(Json::Null, Json::str)),
            ("source_digest", Json::str(&self.source_digest.to_hex())),
        ])
    }

    /// Strictly decodes a `FMT-TICKET-1` JSON document, enforcing exact keys, positive mass, and monotonic clocks.
    pub fn decode_json(raw: &str) -> Result<Self, WireDecodeError> {
        let parsed = parse_strict_json(raw)?;
        let Json::Obj(pairs) = &parsed else {
            return Err(WireDecodeError::verification("FMT-TICKET-1 must be a JSON object"));
        };
        const TICKET_KEYS: [&str; 13] = [
            "schema",
            "ticket_id",
            "rev",
            "supersedes",
            "load_genealogy",
            "mass_ug",
            "first_contact_us",
            "departed_us",
            "arrived_us",
            "discharged_us",
            "revolutions",
            "e_ticket_ref",
            "source_digest",
        ];
        for (k, _) in pairs {
            if !TICKET_KEYS.contains(&k.as_str()) {
                return Err(WireDecodeError::verification(format!("FMT-TICKET-1: unexpected key {k:?}")));
            }
        }
        if parsed.get("schema") != Some(&Json::str("FMT-TICKET-1")) {
            return Err(WireDecodeError::verification("FMT-TICKET-1 schema mismatch"));
        }
        let ticket_id = match parsed.get("ticket_id") {
            Some(Json::Str(s)) if !s.is_empty() => s.clone(),
            _ => return Err(WireDecodeError::verification("FMT-TICKET-1 missing ticket_id")),
        };
        let rev = parse_exact_u16(
            parsed.get("rev").ok_or_else(|| WireDecodeError::verification("missing rev"))?,
            "rev",
        )?;
        let supersedes = match parsed.get("supersedes") {
            Some(Json::Null) => None,
            Some(Json::Str(h)) => Some(
                ContentHash::from_hex(h)
                    .ok_or_else(|| WireDecodeError::verification("invalid supersedes hex digest"))?,
            ),
            _ => return Err(WireDecodeError::verification("supersedes must be hex string or null")),
        };
        let load_genealogy = match parsed.get("load_genealogy") {
            Some(Json::Arr(items)) if !items.is_empty() => {
                let mut out = Vec::with_capacity(items.len());
                for item in items {
                    match item {
                        Json::Str(s) if !s.is_empty() => out.push(s.clone()),
                        _ => return Err(WireDecodeError::verification("load_genealogy elements must be non-empty strings")),
                    }
                }
                out
            }
            _ => return Err(WireDecodeError::verification("missing or empty load_genealogy array")),
        };
        let mass_ug = parse_exact_i128(
            parsed.get("mass_ug").ok_or_else(|| WireDecodeError::verification("missing mass_ug"))?,
            "mass_ug",
        )?;
        if mass_ug <= 0 {
            return Err(WireDecodeError::verification("FMT-TICKET-1 mass_ug must be strictly positive"));
        }
        let first_contact_us = parse_exact_i64(
            parsed.get("first_contact_us").ok_or_else(|| WireDecodeError::verification("missing first_contact_us"))?,
            "first_contact_us",
        )?;
        let opt_time = |key: &str| -> Result<Option<i64>, WireDecodeError> {
            match parsed.get(key) {
                Some(Json::Null) => Ok(None),
                Some(v) => parse_exact_i64(v, key).map(Some),
                None => Err(WireDecodeError::verification(format!("missing {key}"))),
            }
        };
        let departed_us = opt_time("departed_us")?;
        let arrived_us = opt_time("arrived_us")?;
        let discharged_us = opt_time("discharged_us")?;
        // Monotonic lifecycle clock invariant: first_contact <= departed <= arrived <= discharged (when present).
        let mut last_t = first_contact_us;
        for (label, maybe_t) in [
            ("departed_us", departed_us),
            ("arrived_us", arrived_us),
            ("discharged_us", discharged_us),
        ] {
            if let Some(t) = maybe_t {
                if t < last_t {
                    return Err(WireDecodeError::verification(format!(
                        "FMT-TICKET-1 {label} ({t}) precedes prior lifecycle timestamp ({last_t})"
                    )));
                }
                last_t = t;
            }
        }
        let revolutions = parse_exact_u32(
            parsed.get("revolutions").ok_or_else(|| WireDecodeError::verification("missing revolutions"))?,
            "revolutions",
        )?;
        let e_ticket_ref = match parsed.get("e_ticket_ref") {
            Some(Json::Null) => None,
            Some(Json::Str(s)) if !s.is_empty() => Some(s.clone()),
            _ => return Err(WireDecodeError::verification("e_ticket_ref must be non-empty string or null")),
        };
        let source_digest = match parsed.get("source_digest") {
            Some(Json::Str(h)) => ContentHash::from_hex(h)
                .ok_or_else(|| WireDecodeError::verification("invalid source_digest hex"))?,
            _ => return Err(WireDecodeError::verification("missing source_digest")),
        };
        Ok(Self {
            ticket_id,
            rev,
            supersedes,
            load_genealogy,
            mass_ug,
            first_contact_us,
            departed_us,
            arrived_us,
            discharged_us,
            revolutions,
            e_ticket_ref,
            source_digest,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fconc_core::blake3::hash_bytes;
    use fconc_core::refusal::RefusalCode;

    #[test]
    fn ticket_round_trip_and_json_number_refusal() {
        let t = DeliveryTicket {
            ticket_id: "ticket:00000000000000010000000000000001".to_owned(),
            rev: 2,
            supersedes: Some(hash_bytes(b"rev-1")),
            load_genealogy: vec!["load:root".to_owned(), "load:child-1".to_owned()],
            mass_ug: 18_500_000_000_000,
            first_contact_us: 1_796_000_000_000_000,
            departed_us: Some(1_796_000_300_000_000),
            arrived_us: Some(1_796_001_500_000_000),
            discharged_us: None,
            revolutions: 145,
            e_ticket_ref: Some("ET-2026-0091".to_owned()),
            source_digest: hash_bytes(b"raw-ticket-bytes"),
        };
        let json = t.to_json().encode();
        assert_eq!(DeliveryTicket::decode_json(&json).unwrap(), t);

        // Sending mass_ug as JSON number must refuse 175.
        let bad = json.replace("\"18500000000000\"", "18500000000000");
        assert_eq!(DeliveryTicket::decode_json(&bad).unwrap_err().refusal, Some(RefusalCode::NonCanonicalExactInteger));
    }
}
