/** What the build and the terminal page draw alike: a colored answer, and the name of an example. */

const esc = (s: string) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;");
/** An answer as indented JSON, its keys, strings and words marked for color. */
export const paint = (answer: unknown) =>
  esc(JSON.stringify(answer, null, 2)).replace(/("(?:\\.|[^"\\])*")(\s*:)?|\b(true|false|null)\b/g, (m, text, colon, word) =>
    colon ? `<b>${text}</b>${colon}` : word ? `<i>${word}</i>` : `<span>${text ?? m}</span>`,
  );

/** An example's file in words, or its arguments when it takes no file. */
const label = (example: string, verb: string) => {
  const file = example.match(/([^/\s]+)\.json/)?.[1];
  return file ? file.replaceAll("_", " ") : example.slice(verb.length).trim() || "on its own";
};
/** The options of an example, each with its value. */
const options = (example: string) => example.split(/ (?=--)/).slice(1);
/** Names for all the examples of a command. Where two take the same file, each also says what it asks for that the other doesn't. */
export const labels = (examples: string[], verb: string) => {
  const names = examples.map((e) => label(e, verb));
  return examples.map((e, i) => {
    const same = examples.filter((_, j) => names[j] === names[i]);
    const own = options(e).filter((o) => !same.every((x) => options(x).includes(o)));
    return same.length > 1 && own.length ? `${names[i]} ${own.join(" ")}` : names[i]!;
  });
};
