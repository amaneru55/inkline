import { describe, expect, it } from "vitest";
import {
  parseAsset,
  parseBook,
  parseContentIdentity,
  parseFolderImportFile,
  parseRelease,
  parseSeries,
} from "./schema";

const source = {
  id: "source:local-folder:one",
  kind: "local-folder",
  name: "One",
} as const;

const identity = {
  series: {
    id: "series:one",
    title: "One",
    authors: ["A. Writer"],
    status: "ongoing",
    source,
    createdAt: "2026-08-04T00:00:00Z",
    updatedAt: "2026-08-04T00:00:00Z",
  },
  books: [
    {
      id: "book:one:001",
      seriesId: "series:one",
      title: "Volume 1",
      index: 0,
      source,
      createdAt: "2026-08-04T00:00:00Z",
      updatedAt: "2026-08-04T00:00:00Z",
    },
  ],
  releases: [
    {
      id: "release:one:001:default",
      bookId: "book:one:001",
      title: "Volume 1",
      source,
      preferred: true,
      createdAt: "2026-08-04T00:00:00Z",
      updatedAt: "2026-08-04T00:00:00Z",
    },
  ],
  assets: [
    {
      id: "asset:one:001:default",
      releaseId: "release:one:001:default",
      source,
      kind: "folder",
      createdAt: "2026-08-04T00:00:00Z",
      updatedAt: "2026-08-04T00:00:00Z",
    },
  ],
} as const;

describe("target content identity schema", () => {
  it("parses a Series, Book, Release, and Asset hierarchy", () => {
    expect(parseContentIdentity(identity)).toEqual(identity);
    expect(parseSeries(identity.series)).toEqual(identity.series);
    expect(parseBook(identity.books[0])).toEqual(identity.books[0]);
    expect(parseRelease(identity.releases[0])).toEqual(identity.releases[0]);
    expect(parseAsset(identity.assets[0])).toEqual(identity.assets[0]);
    expect(parseFolderImportFile({ path: "D:/library/One" })).toEqual({
      path: "D:/library/One",
    });
  });

  it("rejects Books assigned to another Series", () => {
    expect(() =>
      parseContentIdentity({
        ...identity,
        books: [{ ...identity.books[0], seriesId: "series:another" }],
      }),
    ).toThrow();
  });

  it("rejects releases and assets with dangling parents", () => {
    expect(() =>
      parseContentIdentity({
        ...identity,
        releases: [{ ...identity.releases[0], bookId: "book:missing" }],
      }),
    ).toThrow();

    expect(() =>
      parseContentIdentity({
        ...identity,
        assets: [{ ...identity.assets[0], releaseId: "release:missing" }],
      }),
    ).toThrow();
  });

  it("rejects multiple preferred releases for the same Book", () => {
    expect(() =>
      parseContentIdentity({
        ...identity,
        releases: [
          identity.releases[0],
          {
            ...identity.releases[0],
            id: "release:one:001:alternate",
          },
        ],
      }),
    ).toThrow();
  });

  it("allows a Book to have no preferred Release while preference is unresolved", () => {
    expect(
      parseContentIdentity({
        ...identity,
        releases: [{ ...identity.releases[0], preferred: false }],
      }).releases[0]?.preferred,
    ).toBe(false);
  });
});
