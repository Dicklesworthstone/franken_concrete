/** What the build and the terminal page draw alike: a colored answer, and the name of an example. */

const esc = (s: string) => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;");
/** An answer as indented JSON, its keys, strings and words marked for color. */
export const paint = (answer: unknown) =>
  esc(JSON.stringify(answer, null, 2)).replace(/("(?:\\.|[^"\\])*")(\s*:)?|\b(true|false|null)\b/g, (m, text, colon, word) =>
    colon ? `<b>${text}</b>${colon}` : word ? `<i>${word}</i>` : `<span>${text ?? m}</span>`,
  );

/** An example's file in words, or its arguments when it takes no file. */
export const label = (example: string, verb: string) => {
  const file = example.match(/([^/\s]+)\.json/)?.[1];
  return file ? file.replaceAll("_", " ") : example.slice(verb.length).trim() || "on its own";
};
