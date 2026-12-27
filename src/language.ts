// The languages of the user interface. The choice is not stored: the app
// remembers nothing between sessions.

export type Language = "en" | "fi";

/** The same thing in every language, as the Rust side sends reports and messages. */
export type InEveryLanguage<T> = Record<Language, T>;

/** Each language in its own words, in the order of the language list. */
export const LANGUAGES: InEveryLanguage<string> = { en: "English", fi: "Suomi" };

export function isLanguage(value: string): value is Language {
  return Object.hasOwn(LANGUAGES, value);
}

/** The first language of the system that the app has, or English. `preferred` is `navigator.languages`. */
export function firstLanguage(preferred: readonly string[]): Language {
  return preferred.map((tag) => tag.split(/[-_]/)[0]?.toLowerCase() ?? "").find(isLanguage) ?? "en";
}
