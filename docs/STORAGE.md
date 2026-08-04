# Local Storage

Inkline stores durable local library data in SQLite through Rust/Tauri. The first storage layer is intentionally small: it provides schema initialization plus basic read/write services without building a full frontend library UI.

## SQLite Choice

The current implementation uses `rusqlite 0.40.1` with the `bundled` feature.

`rusqlite` is the better fit for this stage because Inkline needs an embedded, local-first SQLite database with short transactions and simple Tauri command boundaries. It avoids adding an async runtime contract to the storage layer and keeps migrations easy to inspect.

`sqlx 0.9.0` remains a good future option if Inkline later needs async pooled database access, compile-time query checking, or a larger service layer. Those tradeoffs are not necessary for the current local desktop storage foundation.

Official docs checked before adding the dependency:

- `rusqlite`: https://docs.rs/rusqlite/0.40.1/rusqlite/
- `sqlx`: https://docs.rs/sqlx/0.9.0/sqlx/

## Database Path

The database file is resolved with Tauri's app config directory API and named:

```text
library.sqlite3
```

This keeps it beside app configuration while separating business data from `settings.json`.

## Schema Versioning

SQLite `PRAGMA user_version` is the migration anchor.

Version `1` creates:

- `source`
- `manga`
- `chapter`
- `page`
- `library_item`
- `reading_progress`

Version `2` is implemented as an additive compatibility migration. It:

- creates `series`, `book`, `release`, and `asset`
- deterministically maps every v1 Manga/Chapter to a Series/Book plus one preferred default Release and Asset
- adds target references to `page`, `library_item`, and `reading_progress`
- validates row counts and all backfilled references before committing
- keeps v1 tables and DTOs available while callers move to the new hierarchy

The v1→v2 step runs in one transaction, records `user_version = 2` only after validation, and rolls back schema changes and data backfills together on failure. New compatibility imports dual-write both hierarchies. Rust returns a target identity snapshot and the frontend validates it without requiring the current UI to consume it yet.

Future migrations must:

- read the current `user_version`
- run ordered migration steps inside transactions
- update `user_version` only after the step succeeds
- avoid destructive rewrites unless an explicit backup/restore path exists

The next migrations must evolve the v2 compatibility model without losing existing data:

- add metadata candidates, field provenance, confidence, and user locks
- allow multiple Books per Series and multiple Releases/Assets per Book instead of only the default compatibility mapping
- add explicit page order metadata so a user-defined drag order can be distinguished from the default natural order
- add normalized tags, bookmarks, automation settings, duplicate fingerprints, and PageView overrides
- add cover candidates, selected-cover provenance, crop/focal parameters, managed cover assets, and user locks

This does not need to be one large migration. Each migration must keep the application able to open an existing v1 or v2 library, verify row counts and references, and roll back or restore from backup if validation fails.

## Target Content Hierarchy

Durable content follows this ownership chain:

```text
series
  -> book
    -> release
      -> asset
        -> page
```

- A `series` is the user-visible work.
- A `book` is a logical volume, chapter, issue, omnibus, or extra with both display and sort numbers.
- A `release` describes a specific language, translation group, revision, source layout, and quality variant of the same book.
- An `asset` is the actual folder, archive, or remote object. Exact duplicate assets are identified by content hash and are not modeled as distinct releases by default.
- A `page` references immutable source content. Durable records never point at an archive session's temporary extracted path.

`PageView` is usually computed rather than stored as a copied image. Durable PageView data stores only transformation decisions and user overrides such as split position, page order, pairing, crop, rotation, and the algorithm version used.

## Runtime Boundary

Rust owns:

- opening and configuring SQLite
- schema initialization and migrations
- transactions and indexes
- library snapshot writes
- reading progress persistence

Frontend TypeScript owns:

- typed infrastructure adapters
- Zod validation of command responses
- UI state and query orchestration

The frontend must not open SQLite directly and must not use `localStorage` for real library data.

## Local Folder Import

The first import service is path driven. The frontend passes a selected folder path to Rust, and Rust performs the durable work:

- recursively scans the folder
- filters supported image extensions
- naturally sorts page paths
- creates one local source, one Manga/Chapter compatibility snapshot, pages, and one library item
- creates and returns the corresponding Series/Book/default Release/Asset identity
- dual-writes compatibility and target hierarchy references
- writes the generated snapshot to SQLite in a transaction
- returns the persisted snapshot as a typed DTO

The frontend now includes a folder picker, manual path entry, a minimal persisted-item list, and snapshot details. Duplicate handling, metadata editing, archive import, multi-chapter splitting, and full library lifecycle UI are still future work on the same storage boundary.

When an import or snapshot read returns local file pages, Rust adds those exact files to Tauri's asset protocol scope before the frontend renders them. This also restores access after an app restart and avoids a global filesystem wildcard. The reader loads and saves `reading_progress` through the typed storage adapter.

## Page Ordering

Page order follows a two-level rule:

1. New folder files and archive entries receive a deterministic natural order derived from their relative path and file name.
2. A user drag operation writes an explicit order that takes precedence and survives restart.

Rescanning matches pages by stable resource identity. Existing pages keep their manual relative order, removed pages disappear, and newly discovered pages are appended in natural order. “Reset to automatic order” clears the explicit override and recomputes the natural order. The same service owns folder paths and archive entry paths so the UI does not contain source-specific sorting logic.

## Covers

Series, Book, and Release may each have a selected cover. A Series without an explicit selection inherits the cover of its preferred Book/Release, so version switching does not require duplicate cover records.

Automatic selection runs after the file list and effective page order are stable:

1. Keep a user-selected and locked cover.
2. Search the Asset file list case-insensitively for explicit cover names such as `cover`, `front`, `folder`, `poster`, and `封面`, while excluding back-cover names such as `back`, `rear`, and `封底`.
3. If no reliable named candidate exists, use the first Page in the final effective order, including a persisted manual order.

Multiple named candidates are ranked deterministically by explicit-name priority, proximity to the Asset root, usable dimensions/quality, and natural path order. The candidate list is retained separately from the selected result so the choice remains explainable and can be recomputed after a rescan.

Users may select any existing Page or another local image, then optionally store crop and focal-position parameters. InkNest creates a non-destructive managed cover asset instead of relying only on the external path. Store its scope, provenance, original Page/Asset reference or source-path fingerprint, generated content hash, dimensions, crop/focal parameters, algorithm version, selection time, and lock state. A user selection is locked until “Reset to automatic cover” is requested; rescans may update candidates but cannot replace it.

Managed cover assets are durable library data and survive source moves or removal of the original page. Derived thumbnails remain disposable cache data. Cover cleanup is separate from archive-session temp cleanup and must retain every asset referenced by a selected cover.

## Archive Sessions and Temporary Pages

ZIP/CBZ support is session based. Opening an archive reads its directory and metadata first; it must not extract the complete archive. If encrypted entries are detected, the command returns a typed `password-required` result before a page is exposed. Password values are never logged and are kept in memory for the reading session by default.

The archive page provider extracts only the current page and a small preload window into an app-owned session directory beneath the system temporary directory. A manifest records the archive identity, session creation/access time, extracted entries and byte usage. Durable library rows reference the archive and entry path, never the temporary extracted path.

Cleanup has three independent safety paths:

- close-document cleanup, immediate or delayed according to user settings
- normal application-exit cleanup
- startup scavenging for expired session directories left by crashes or forced termination

The default is delayed close-document cleanup so reopening is fast without allowing an unbounded cache. Users can select immediate cleanup or configure the delay and cache-size ceiling. Cache deletion must be safe to retry and must never delete durable library data or arbitrary directories outside the app-owned temp root.

## Tags

Tags belong to library metadata rather than source metadata. Tag values are trimmed, normalized for lookup, deduplicated case-insensitively, and retain one display form. The storage API will expose tag assignment plus tag-aware library queries; the frontend must not filter a large library by loading every row and parsing `tags_json`.

Tags remain user organization metadata. Automatically detected language, author, translator, release group, layout, and status are structured fields and must not be silently converted into user tags.

## Import Metadata Candidates

Folder names and archive file names pass through the same deterministic local parser before import. The parser may emit series title, author, book number/type, language, translation group, release layout and edition candidates together with confidence and the original unmodified name. Parsing is advisory: an unrecognized name still imports and no network lookup is required.

Safe automation is enabled by default. High-confidence candidates can create or join Series/Book/Release automatically. Low-confidence candidates remain separate and appear in a non-blocking review queue; import and reading do not wait for confirmation. Accepted automatic values, candidate values, user edits, source, confidence, and lock state are stored separately. Later rescans may refresh candidates but must not overwrite locked user values.

## Automation Settings and Decisions

Automatic grouping, release selection, metadata extraction, page ordering, cover selection, wide-page splitting, facing-page joining, file watching, and cache cleanup have explicit policy records. Policies support global defaults plus later library/series overrides. Automatic cover selection is enabled by default, while explicit user covers remain locked until reset.

Every automatic decision must be explainable and reversible. Store the rule or algorithm version, inputs/fingerprints, confidence, result, timestamp, and whether the user overrode it. User corrections take precedence until explicitly unlocked.

Safety invariants are not optional settings: passwords are never logged or stored in plain text, temporary storage always has a hard size boundary and eventual cleanup, and source files are never modified or deleted by grouping, duplicate detection, or PageView generation.

## Bookmarks and Progress

Reading progress is stored at two levels:

- exact progress for a Release and its Page/PageView position
- a Series/Book continuation pointer that chooses the user's preferred or most recently used Release

A bookmark stores the exact Series, Book, Release and Page anchor plus optional PageView position, title, note, thumbnail reference, and creation time. A cross-release mapping is an additional best-effort link; failure to map must never destroy or move the original bookmark.

## Current Commands

- `storage_init_database`
- `storage_import_local_folder`
- `storage_list_library_items`
- `storage_upsert_library_snapshot`
- `storage_get_library_snapshot`
- `storage_upsert_reading_progress`
- `storage_get_reading_progress`
