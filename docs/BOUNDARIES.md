# Frontend, Rust, and Validation Boundaries

This document records the current boundary decisions for Inkline. The goal is to keep the reader fast, keep privacy-sensitive work in the right process, and avoid turning the frontend into a hidden backend.

## Current Placement

The current `src/core/library` and `src/core/reader` modules are frontend TypeScript core modules.

They are intentionally pure:

- no React
- no HeroUI, Tailwind, or Motion
- no Tauri command calls
- no filesystem or database access
- no credentials

They currently define first-version semantics such as `Manga`, `Chapter`, `Page`, folder import plans, reader page navigation, preload windows, and reading progress snapshots. The target shared semantics are `Series`, `Book`, `Release`, `Asset`, `Page`, `PageView`, bookmarks, automation decisions, and progress. Existing names remain compatibility DTOs until an incremental migration is complete; they are not the final storage or import backend.

## Frontend Responsibilities

Frontend TypeScript owns user interaction and lightweight product state:

- UI state, view state, and optimistic interaction state
- reader navigation state, layout preferences, and viewport-adjacent calculations
- pure transformations used by UI, such as natural sorting, filtering, grouping, and display model mapping
- runtime validation at JavaScript boundaries
- React providers, hooks, Storybook stories, component tests, and interaction tests
- calls to Tauri commands through typed infrastructure adapters

Frontend code must not directly access local files, SQLite, credentials, or long-running background jobs.

## Rust Responsibilities

Rust/Tauri owns platform, storage, and heavy work:

- filesystem access, directory scanning, file watching, and path permissions
- archive reading, range reads, and page extraction
- cover-candidate scanning, managed cover copies, thumbnail generation, crop rendering, and reference-safe cleanup
- SQLite, migrations, transactions, indexes, and backup/restore primitives
- cache directories, large file lifecycle, and page resource resolution
- background tasks for import, indexing, downloads, OCR, translation, cleanup, and retry
- OS integrations such as menu, tray, windows, app config paths, secure storage, and notifications
- credential-sensitive online source and cloud storage requests
- CPU/GPU-heavy OCR, image processing, cleanup, and embedding pipelines

Rust should return typed data transfer objects to the frontend. Frontend code may validate those DTOs at the boundary before using them.

## Shared Semantics

The frontend core models are allowed to mirror backend DTOs when the shape is part of product semantics.

Examples:

- `Series`
- `Book`
- `Release`
- `Asset`
- `Page`
- `PageView`
- `LibraryItem`
- `ReadingProgress`
- `Bookmark`
- `MetadataCandidate`
- `CoverCandidate`
- `AutomationDecision`
- `ReaderPreferences`
- import plans and diagnostics

The shared shape should remain stable, serializable, and versionable. Backend persistence models may differ from frontend DTOs when needed for indexes, migrations, or performance.

## Runtime Validation Strategy

Use runtime validation for untrusted or versioned data:

- Tauri command responses entering the frontend
- import/export files
- cloud sync payloads
- backup and restore payloads
- plugin manifests
- online source and cloud adapter configuration
- user-editable settings, theme packages, shortcuts, and reader presets

Do not validate every internal object on every interaction. Once data has crossed a trusted boundary and has been parsed, internal pure functions should use TypeScript types directly.

Performance-sensitive reader paths must not run schema validation per frame, per scroll event, or per page paint.

## Zod Decision

Zod is the preferred TypeScript runtime validation library for frontend boundaries because it provides TypeScript-first schemas, inferred static types, browser support, JSON Schema conversion, and zero external dependencies.

Planned usage:

- define schemas beside boundary DTOs
- export `parse*` or `safeParse*` functions from boundary modules
- use parsed values in app providers, Tauri infrastructure adapters, import/export, and sync code
- keep high-frequency reader internals as plain typed functions

Current status: `zod@4.4.3` was reconfirmed as the current npm latest version on 2026-08-04 and is installed. During active development, `pnpm-workspace.yaml` sets `minimumReleaseAge` to 60 minutes. Before release, raise the value back to a stricter window such as 1440 minutes.

`allowBuilds` only allows reviewed dependency build scripts. At the moment, `esbuild` is explicitly allowed because it is required by the Vite/Storybook toolchain. Do not enable `dangerouslyAllowAllBuilds`.

## Import Flow Boundary

The target local folder import flow is:

```text
User chooses path in UI
  -> Rust scans the directory and filters permissions
  -> Rust returns candidate file DTOs
  -> Frontend validates DTOs at the boundary
  -> Rust/core parses metadata and computes Series / Book / Release grouping decisions
  -> High-confidence safe decisions are applied automatically
  -> Low-confidence items remain separate and appear in a non-blocking review queue
  -> Rust writes library records, pages, automation decisions, cache metadata, and tasks to SQLite
  -> Frontend refreshes query data and opens the reader
```

The currently implemented flow is shorter: after path selection, Rust scans and sorts the folder, creates a target Series/Book/default Release/Asset identity, and persists only that hierarchy in SQLite. The returned DTO also contains Manga/Chapter compatibility fields for the current UI. The frontend validates and retains the target identity before refreshing the library, but it does not yet expose metadata candidates, confidence, grouping decisions, or user locks. The TypeScript folder import plan remains a pure helper for semantics and tests, while Rust is already authoritative for persisted imports.

## Reader Flow Boundary

The target reader flow is:

```text
Frontend requests Release open
  -> Rust resolves page records and page resource handles
  -> Frontend validates Release/Page/PageView DTOs
  -> Frontend reader state manages navigation, PageView preferences, and preload intent
  -> Rust resolves actual page bytes or safe URLs on demand
  -> Frontend renders images and reports progress
  -> Rust persists exact Release progress and Series/Book continuation progress
```

The frontend owns immediate navigation responsiveness. Rust owns durable progress, resource resolution, and cache lifecycle.

The current reader uses a slot-based compound component backed by the shared `core/reader` state. It restores persisted chapter progress, writes progress after button or keyboard navigation, and renders local pages through `convertFileSrc`. Rust dynamically adds only file resources from the returned library snapshot to the asset protocol scope. Cross-platform paths and packaged-app behavior still require explicit verification.

## Storage Boundary

Local library storage is owned by Rust. The SQLite database lives under the Tauri app config directory as `library.sqlite3`, next to `settings.json` but with a separate lifecycle.

Frontend TypeScript may call storage through typed infrastructure adapters only. It validates Tauri command responses with Zod schemas in `src/core/storage`, then passes parsed DTOs into app state or future query caches. It must not construct SQL, open SQLite files, or use `localStorage` for library data.

Rust owns schema initialization, transactions, indexes, SQLite pragmas, and durable writes. The current pre-release schema v1 directly stores Series/Book/Release/Asset/Page plus library and progress records; Manga/Chapter remain DTOs only. Known development-only draft databases are transactionally rebuilt, while unknown structures are rejected without deletion. After the first release, schema v1 becomes immutable and future changes require monotonic, idempotent migrations for real multi-Book/multi-Release grouping, PageView overrides, bookmarks, tags, automation decisions, field provenance, and locks.

Local folder import is also owned by Rust once a folder path is selected. Rust scans, filters, sorts, creates persistence DTOs, and writes the snapshot to SQLite. The frontend may initiate the command and validate the returned snapshot, but it should not perform the authoritative persisted import.
