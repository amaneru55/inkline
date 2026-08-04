import * as z from "zod";

export const sourceKinds = [
  "local-folder",
  "local-archive",
  "online",
  "cloud",
  "generated",
] as const;

export const imageExtensions = ["avif", "gif", "jpeg", "jpg", "png", "webp"] as const;

export const mangaStatuses = ["unknown", "ongoing", "completed", "hiatus"] as const;
export const assetKinds = ["folder", "archive", "remote", "generated"] as const;

export const sourceKindSchema = z.enum(sourceKinds);
export const imageExtensionSchema = z.enum(imageExtensions);
export const mangaStatusSchema = z.enum(mangaStatuses);
export const assetKindSchema = z.enum(assetKinds);

export const mangaIdSchema = z.custom<MangaId>(
  (value) => typeof value === "string" && value.startsWith("manga:"),
);
export const chapterIdSchema = z.custom<ChapterId>(
  (value) => typeof value === "string" && value.startsWith("chapter:"),
);
export const pageIdSchema = z.custom<PageId>(
  (value) => typeof value === "string" && value.startsWith("page:"),
);
export const sourceIdSchema = z.custom<SourceId>(
  (value) => typeof value === "string" && value.startsWith("source:"),
);
export const libraryItemIdSchema = z.custom<LibraryItemId>(
  (value) => typeof value === "string" && value.startsWith("library-item:"),
);
export const seriesIdSchema = z.custom<SeriesId>(
  (value) => typeof value === "string" && value.startsWith("series:"),
);
export const bookIdSchema = z.custom<BookId>(
  (value) => typeof value === "string" && value.startsWith("book:"),
);
export const releaseIdSchema = z.custom<ReleaseId>(
  (value) => typeof value === "string" && value.startsWith("release:"),
);
export const assetIdSchema = z.custom<AssetId>(
  (value) => typeof value === "string" && value.startsWith("asset:"),
);

const optionalPageDimensionSchema = z.preprocess(
  (value) => (value === null ? undefined : value),
  z.number().int().positive().optional(),
);

export const sourceRefSchema = z.object({
  id: sourceIdSchema,
  kind: sourceKindSchema,
  name: z.string().min(1),
});

export const pageResourceSchema = z.discriminatedUnion("kind", [
  z.object({
    kind: z.literal("file"),
    path: z.string().min(1),
  }),
  z.object({
    archivePath: z.string().min(1),
    entryPath: z.string().min(1),
    kind: z.literal("archive-entry"),
  }),
  z.object({
    kind: z.literal("remote"),
    url: z.string().url(),
  }),
  z.object({
    kind: z.literal("generated"),
    key: z.string().min(1),
  }),
]);

export const mangaSchema = z.object({
  id: mangaIdSchema,
  title: z.string().min(1),
  authors: z.array(z.string().min(1)),
  status: mangaStatusSchema,
  source: sourceRefSchema,
  createdAt: z.string().min(1),
  updatedAt: z.string().min(1),
});

export const chapterSchema = z.object({
  id: chapterIdSchema,
  mangaId: mangaIdSchema,
  title: z.string().min(1),
  index: z.number().int().nonnegative(),
  source: sourceRefSchema,
  createdAt: z.string().min(1),
  updatedAt: z.string().min(1),
});

export const pageSchema = z.object({
  id: pageIdSchema,
  chapterId: chapterIdSchema,
  index: z.number().int().nonnegative(),
  resource: pageResourceSchema,
  displayName: z.string().min(1),
  width: optionalPageDimensionSchema,
  height: optionalPageDimensionSchema,
});

export const libraryItemSchema = z.object({
  id: libraryItemIdSchema,
  mangaId: mangaIdSchema,
  title: z.string().min(1),
  favorite: z.boolean(),
  tags: z.array(z.string().min(1)),
  rating: z.number().min(0).max(5).nullable(),
  lastReadAt: z.string().min(1).nullable(),
  createdAt: z.string().min(1),
  updatedAt: z.string().min(1),
});

export const seriesSchema = z.object({
  id: seriesIdSchema,
  title: z.string().min(1),
  authors: z.array(z.string().min(1)),
  status: mangaStatusSchema,
  source: sourceRefSchema,
  createdAt: z.string().min(1),
  updatedAt: z.string().min(1),
});

export const bookSchema = z.object({
  id: bookIdSchema,
  seriesId: seriesIdSchema,
  title: z.string().min(1),
  index: z.number().int().nonnegative(),
  source: sourceRefSchema,
  createdAt: z.string().min(1),
  updatedAt: z.string().min(1),
});

export const releaseSchema = z.object({
  id: releaseIdSchema,
  bookId: bookIdSchema,
  title: z.string().min(1),
  source: sourceRefSchema,
  preferred: z.boolean(),
  createdAt: z.string().min(1),
  updatedAt: z.string().min(1),
});

export const assetSchema = z.object({
  id: assetIdSchema,
  releaseId: releaseIdSchema,
  source: sourceRefSchema,
  kind: assetKindSchema,
  createdAt: z.string().min(1),
  updatedAt: z.string().min(1),
});

export const contentIdentitySchema = z
  .object({
    series: seriesSchema,
    books: z.array(bookSchema),
    releases: z.array(releaseSchema),
    assets: z.array(assetSchema),
  })
  .superRefine((identity, context) => {
    const bookIds = new Set(identity.books.map((book) => book.id));
    const releaseIds = new Set(identity.releases.map((release) => release.id));
    const preferredByBook = new Map<BookId, number>();

    for (const [index, book] of identity.books.entries()) {
      if (book.seriesId !== identity.series.id) {
        context.addIssue({
          code: "custom",
          message: `Book ${book.id} does not belong to Series ${identity.series.id}`,
          path: ["books", index, "seriesId"],
        });
      }
    }

    for (const [index, release] of identity.releases.entries()) {
      if (!bookIds.has(release.bookId)) {
        context.addIssue({
          code: "custom",
          message: `Release ${release.id} references an unknown Book`,
          path: ["releases", index, "bookId"],
        });
      }

      if (release.preferred) {
        preferredByBook.set(release.bookId, (preferredByBook.get(release.bookId) ?? 0) + 1);
      }
    }

    for (const [bookId, count] of preferredByBook) {
      if (count > 1) {
        context.addIssue({
          code: "custom",
          message: `Book ${bookId} has multiple preferred Releases`,
          path: ["releases"],
        });
      }
    }

    for (const [index, asset] of identity.assets.entries()) {
      if (!releaseIds.has(asset.releaseId)) {
        context.addIssue({
          code: "custom",
          message: `Asset ${asset.id} references an unknown Release`,
          path: ["assets", index, "releaseId"],
        });
      }
    }
  });

export const folderImportFileSchema = z.object({
  path: z.string().min(1),
});

export const folderImportPlanSchema = z.object({
  source: sourceRefSchema,
  manga: mangaSchema,
  chapter: chapterSchema,
  pages: z.array(pageSchema),
});

export type SourceKind = (typeof sourceKinds)[number];
export type ImageExtension = (typeof imageExtensions)[number];
export type MangaStatus = (typeof mangaStatuses)[number];
export type AssetKind = (typeof assetKinds)[number];

export type MangaId = `manga:${string}`;
export type ChapterId = `chapter:${string}`;
export type PageId = `page:${string}`;
export type SourceId = `source:${string}`;
export type LibraryItemId = `library-item:${string}`;
export type SeriesId = `series:${string}`;
export type BookId = `book:${string}`;
export type ReleaseId = `release:${string}`;
export type AssetId = `asset:${string}`;

export type SourceRef = {
  id: SourceId;
  kind: SourceKind;
  name: string;
};

export type PageResource =
  | {
      kind: "file";
      path: string;
    }
  | {
      archivePath: string;
      entryPath: string;
      kind: "archive-entry";
    }
  | {
      kind: "remote";
      url: string;
    }
  | {
      kind: "generated";
      key: string;
    };

export type Manga = {
  id: MangaId;
  title: string;
  authors: readonly string[];
  status: MangaStatus;
  source: SourceRef;
  createdAt: string;
  updatedAt: string;
};

export type Chapter = {
  id: ChapterId;
  mangaId: MangaId;
  title: string;
  index: number;
  source: SourceRef;
  createdAt: string;
  updatedAt: string;
};

export type Page = {
  id: PageId;
  chapterId: ChapterId;
  index: number;
  resource: PageResource;
  displayName: string;
  width?: number;
  height?: number;
};

export type LibraryItem = {
  id: LibraryItemId;
  mangaId: MangaId;
  title: string;
  favorite: boolean;
  tags: readonly string[];
  rating: number | null;
  lastReadAt: string | null;
  createdAt: string;
  updatedAt: string;
};

export type Series = {
  id: SeriesId;
  title: string;
  authors: readonly string[];
  status: MangaStatus;
  source: SourceRef;
  createdAt: string;
  updatedAt: string;
};

export type Book = {
  id: BookId;
  seriesId: SeriesId;
  title: string;
  index: number;
  source: SourceRef;
  createdAt: string;
  updatedAt: string;
};

export type Release = {
  id: ReleaseId;
  bookId: BookId;
  title: string;
  source: SourceRef;
  preferred: boolean;
  createdAt: string;
  updatedAt: string;
};

export type Asset = {
  id: AssetId;
  releaseId: ReleaseId;
  source: SourceRef;
  kind: AssetKind;
  createdAt: string;
  updatedAt: string;
};

export type ContentIdentity = {
  series: Series;
  books: readonly Book[];
  releases: readonly Release[];
  assets: readonly Asset[];
};

export type FolderImportFile = {
  path: string;
};

export type FolderImportPlan = {
  source: SourceRef;
  manga: Manga;
  chapter: Chapter;
  pages: readonly Page[];
};

export const parseSourceRef = (value: unknown): SourceRef => sourceRefSchema.parse(value);
export const parsePageResource = (value: unknown): PageResource => pageResourceSchema.parse(value);
export const parseManga = (value: unknown): Manga => mangaSchema.parse(value);
export const parseChapter = (value: unknown): Chapter => chapterSchema.parse(value);
export const parsePage = (value: unknown): Page => pageSchema.parse(value);
export const parseLibraryItem = (value: unknown): LibraryItem => libraryItemSchema.parse(value);
export const parseSeries = (value: unknown): Series => seriesSchema.parse(value);
export const parseBook = (value: unknown): Book => bookSchema.parse(value);
export const parseRelease = (value: unknown): Release => releaseSchema.parse(value);
export const parseAsset = (value: unknown): Asset => assetSchema.parse(value);
export const parseContentIdentity = (value: unknown): ContentIdentity =>
  contentIdentitySchema.parse(value);
export const parseFolderImportFile = (value: unknown): FolderImportFile =>
  folderImportFileSchema.parse(value);
export const parseFolderImportPlan = (value: unknown): FolderImportPlan =>
  folderImportPlanSchema.parse(value);
