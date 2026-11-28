import { describe, expect, it } from "vitest";

// Linux Mint (WebKitGTK) froze permanently when the product modal opened.
// These constructs were the only ones unique to that modal; keep them out of the UI.
const sources = import.meta.glob(["../**/*.{ts,tsx,css}", "!../**/*.test.{ts,tsx}", "!../test/**"], {
  query: "?raw",
  import: "default",
  eager: true,
}) as Record<string, string>;

const forbidden: { name: string; pattern: RegExp }[] = [
  { name: "backdrop blur (Tailwind)", pattern: /\bbackdrop-(blur|brightness|contrast|grayscale|hue-rotate|invert|opacity|saturate|sepia)\b/ },
  { name: "backdrop-filter (CSS)", pattern: /backdrop-filter\s*:/ },
  { name: "has-* variant (Tailwind)", pattern: /(^|[\s"'`])(group-|peer-)?has-[a-z[]/ },
  { name: ":has() selector (CSS)", pattern: /:has\(/ },
  { name: 'type="number" input', pattern: /type=["']number["']/ },
];

describe("WebKitGTK-safe styles", () => {
  it("scans the UI sources", () => {
    expect(Object.keys(sources).some((path) => path.endsWith("components/ui/Modal.tsx"))).toBe(true);
    expect(Object.keys(sources).some((path) => path.endsWith("features/products/ProductsView.tsx"))).toBe(true);
  });

  for (const { name, pattern } of forbidden) {
    it(`does not use ${name}`, () => {
      const offenders = Object.entries(sources)
        .filter(([, text]) => pattern.test(text))
        .map(([path]) => path);
      expect(offenders).toEqual([]);
    });
  }
});
