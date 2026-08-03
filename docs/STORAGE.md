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

Future migrations should:

- read the current `user_version`
- run ordered migration steps inside transactions
- update `user_version` only after the step succeeds
- avoid destructive rewrites unless an explicit backup/restore path exists

The next schema migration must make two existing product concepts queryable and durable:

- normalized manga tags and their many-to-many assignment, while keeping migration compatibility with the current `tags_json` field
- explicit page order metadata so a user-defined drag order can be distinguished from the default natural order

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
- creates one local source, one manga, one chapter, pages, and one library item
- writes the generated snapshot to SQLite in a transaction
- returns the persisted snapshot as a typed DTO

The frontend now includes a folder picker, manual path entry, a minimal persisted-item list, and snapshot details. Duplicate handling, metadata editing, archive import, multi-chapter splitting, and full library lifecycle UI are still future work on the same storage boundary.

When an import or snapshot read returns local file pages, Rust adds those exact files to Tauri's asset protocol scope before the frontend renders them. This also restores access after an app restart and avoids a global filesystem wildcard. The reader loads and saves `reading_progress` through the typed storage adapter.

## Page Ordering

Page order follows a two-level rule:

1. New folder files and archive entries receive a deterministic natural order derived from their relative path and file name.
2. A user drag operation writes an explicit order that takes precedence and survives restart.

Rescanning matches pages by stable resource identity. Existing pages keep their manual relative order, removed pages disappear, and newly discovered pages are appended in natural order. “Reset to automatic order” clears the explicit override and recomputes the natural order. The same service owns folder paths and archive entry paths so the UI does not contain source-specific sorting logic.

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

## Import Metadata Candidates

Folder names and archive file names pass through the same deterministic local parser before import. The parser may emit title, author, volume/chapter, language and edition candidates together with confidence and the original unmodified name. Parsing is advisory: an unrecognized name still imports, low-confidence fields remain editable, and no network lookup is required.

The import confirmation stores the accepted values separately from the raw source name and parser candidates. Later rescans may refresh candidates but must not overwrite fields the user has edited explicitly.

## Current Commands

- `storage_init_database`
- `storage_import_local_folder`
- `storage_list_library_items`
- `storage_upsert_library_snapshot`
- `storage_get_library_snapshot`
- `storage_upsert_reading_progress`
- `storage_get_reading_progress`
