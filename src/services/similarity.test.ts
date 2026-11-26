import { expect, it } from "vitest";
import { wordOverlap } from "./similarity";
it("counts unique normalized words and excludes English function words", () => {
  expect(wordOverlap("The FOREST, forest and water", "forest soil")).toEqual({
    shared: ["forest"],
    union: 3,
    percent: 100 / 3,
  });
  expect(wordOverlap("β-cell café", "β cell CAFÉ")?.percent).toBe(100);
});
it("distinguishes missing or empty text from no shared words", () => {
  expect(wordOverlap(null, "forest")).toBeNull();
  expect(wordOverlap("the and", "forest")).toBeNull();
  expect(wordOverlap("forest", "ocean")?.percent).toBe(0);
});
