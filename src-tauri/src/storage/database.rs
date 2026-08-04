use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Runtime};

const DATABASE_FILE_NAME: &str = "library.sqlite3";
const SCHEMA_VERSION: i64 = 1;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseInfo {
    pub path: String,
    pub schema_version: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SourceRef {
    pub id: String,
    pub kind: String,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SeriesRecord {
    pub id: String,
    pub title: String,
    pub authors: Vec<String>,
    pub status: String,
    pub source: SourceRef,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BookRecord {
    pub id: String,
    pub series_id: String,
    pub title: String,
    pub index: i64,
    pub source: SourceRef,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseRecord {
    pub id: String,
    pub book_id: String,
    pub title: String,
    pub source: SourceRef,
    pub preferred: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AssetRecord {
    pub id: String,
    pub release_id: String,
    pub source: SourceRef,
    pub kind: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ContentIdentityRecord {
    pub series: SeriesRecord,
    pub books: Vec<BookRecord>,
    pub releases: Vec<ReleaseRecord>,
    pub assets: Vec<AssetRecord>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MangaRecord {
    pub id: String,
    pub title: String,
    pub authors: Vec<String>,
    pub status: String,
    pub source: SourceRef,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChapterRecord {
    pub id: String,
    pub manga_id: String,
    pub title: String,
    pub index: i64,
    pub source: SourceRef,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PageResource {
    pub kind: String,
    pub path: Option<String>,
    pub archive_path: Option<String>,
    pub entry_path: Option<String>,
    pub url: Option<String>,
    pub key: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PageRecord {
    pub id: String,
    pub chapter_id: String,
    pub index: i64,
    pub resource: PageResource,
    pub display_name: String,
    pub width: Option<i64>,
    pub height: Option<i64>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryItemRecord {
    pub id: String,
    pub manga_id: String,
    pub title: String,
    pub favorite: bool,
    pub tags: Vec<String>,
    pub rating: Option<f64>,
    pub last_read_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySnapshot {
    pub source: SourceRef,
    pub manga: MangaRecord,
    pub chapters: Vec<ChapterRecord>,
    pub pages: Vec<PageRecord>,
    pub library_item: LibraryItemRecord,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<ContentIdentityRecord>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ReadingProgressRecord {
    pub chapter_id: String,
    pub page_id: Option<String>,
    pub page_index: i64,
    pub page_count: i64,
    pub completed: bool,
    pub updated_at: String,
}

#[tauri::command]
pub fn storage_init_database<R: Runtime>(app: AppHandle<R>) -> Result<DatabaseInfo, String> {
    let path = database_path(&app)?;
    initialize_database(&path)
}

#[tauri::command]
pub fn storage_upsert_library_snapshot<R: Runtime>(
    app: AppHandle<R>,
    mut snapshot: LibrarySnapshot,
) -> Result<LibrarySnapshot, String> {
    let path = database_path(&app)?;
    let mut connection = open_database(&path)?;
    snapshot.identity = Some(content_identity_from_snapshot(&snapshot));
    upsert_library_snapshot(&mut connection, &snapshot)?;
    super::allow_local_page_assets(&app, &snapshot)?;
    Ok(snapshot)
}

#[tauri::command]
pub fn storage_get_library_snapshot<R: Runtime>(
    app: AppHandle<R>,
    manga_id: String,
) -> Result<Option<LibrarySnapshot>, String> {
    let path = database_path(&app)?;
    let connection = open_database(&path)?;
    let snapshot = get_library_snapshot(&connection, &manga_id)?;

    if let Some(snapshot) = &snapshot {
        super::allow_local_page_assets(&app, snapshot)?;
    }

    Ok(snapshot)
}

#[tauri::command]
pub fn storage_list_library_items<R: Runtime>(
    app: AppHandle<R>,
) -> Result<Vec<LibraryItemRecord>, String> {
    let path = database_path(&app)?;
    let connection = open_database(&path)?;
    list_library_items(&connection)
}

#[tauri::command]
pub fn storage_upsert_reading_progress<R: Runtime>(
    app: AppHandle<R>,
    progress: ReadingProgressRecord,
) -> Result<ReadingProgressRecord, String> {
    let path = database_path(&app)?;
    let mut connection = open_database(&path)?;
    upsert_reading_progress(&mut connection, &progress)?;
    Ok(progress)
}

#[tauri::command]
pub fn storage_get_reading_progress<R: Runtime>(
    app: AppHandle<R>,
    chapter_id: String,
) -> Result<Option<ReadingProgressRecord>, String> {
    let path = database_path(&app)?;
    let connection = open_database(&path)?;
    get_reading_progress(&connection, &chapter_id)
}

pub fn initialize_database(path: &Path) -> Result<DatabaseInfo, String> {
    let connection = open_connection(path)?;
    ensure_schema(&connection)?;

    Ok(DatabaseInfo {
        path: path.to_string_lossy().into_owned(),
        schema_version: SCHEMA_VERSION,
    })
}

fn database_path<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|path| path.join(DATABASE_FILE_NAME))
        .map_err(|error| format!("Failed to resolve app config directory: {error}"))
}

pub(super) fn open_database(path: &Path) -> Result<Connection, String> {
    let connection = open_connection(path)?;
    ensure_schema(&connection)?;

    Ok(connection)
}

fn open_connection(path: &Path) -> Result<Connection, String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("Failed to create database directory: {error}"))?;
    }

    let connection =
        Connection::open(path).map_err(|error| format!("Failed to open database: {error}"))?;
    connection
        .execute_batch(
            "
            PRAGMA foreign_keys = ON;
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            ",
        )
        .map_err(|error| format!("Failed to configure database: {error}"))?;

    Ok(connection)
}

fn ensure_schema(connection: &Connection) -> Result<(), String> {
    let schema_version = current_schema_version(connection)?;

    if schema_version == SCHEMA_VERSION && is_target_schema_v1(connection)? {
        return Ok(());
    }

    if matches!(schema_version, 1 | 2) && is_known_draft_schema(connection)? {
        return reset_known_draft_schema(connection);
    }

    if schema_version == 0 && !has_user_tables(connection)? {
        return apply_schema_v1(connection);
    }

    Err(format!(
        "Unsupported database schema: user_version={schema_version}"
    ))
}

fn current_schema_version(connection: &Connection) -> Result<i64, String> {
    connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|error| format!("Failed to read schema version: {error}"))
}

fn apply_schema_v1(connection: &Connection) -> Result<(), String> {
    let transaction = connection
        .unchecked_transaction()
        .map_err(|error| format!("Failed to start target schema v1 transaction: {error}"))?;

    create_target_schema_v1(&transaction)?;
    transaction
        .pragma_update(None, "user_version", SCHEMA_VERSION)
        .map_err(|error| format!("Failed to record target schema v1: {error}"))?;
    transaction
        .commit()
        .map_err(|error| format!("Failed to commit target schema v1: {error}"))
}

fn reset_known_draft_schema(connection: &Connection) -> Result<(), String> {
    let transaction = connection
        .unchecked_transaction()
        .map_err(|error| format!("Failed to start draft schema reset: {error}"))?;

    transaction
        .execute_batch(
            "
            DROP TABLE IF EXISTS reading_progress;
            DROP TABLE IF EXISTS library_item;
            DROP TABLE IF EXISTS page;
            DROP TABLE IF EXISTS asset;
            DROP TABLE IF EXISTS \"release\";
            DROP TABLE IF EXISTS book;
            DROP TABLE IF EXISTS series;
            DROP TABLE IF EXISTS chapter;
            DROP TABLE IF EXISTS manga;
            DROP TABLE IF EXISTS source;
            ",
        )
        .map_err(|error| format!("Failed to remove known draft schema: {error}"))?;
    create_target_schema_v1(&transaction)?;
    transaction
        .pragma_update(None, "user_version", SCHEMA_VERSION)
        .map_err(|error| format!("Failed to record reset target schema v1: {error}"))?;
    transaction
        .commit()
        .map_err(|error| format!("Failed to commit draft schema reset: {error}"))
}

fn create_target_schema_v1(connection: &Connection) -> Result<(), String> {
    connection
        .execute_batch(
            "
            CREATE TABLE source (
                id TEXT PRIMARY KEY,
                kind TEXT NOT NULL,
                name TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
            );

            CREATE TABLE series (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                authors_json TEXT NOT NULL,
                status TEXT NOT NULL,
                source_id TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (source_id) REFERENCES source(id) ON DELETE RESTRICT
            );

            CREATE TABLE book (
                id TEXT PRIMARY KEY,
                series_id TEXT NOT NULL,
                title TEXT NOT NULL,
                book_index INTEGER NOT NULL,
                source_id TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (series_id) REFERENCES series(id) ON DELETE CASCADE,
                FOREIGN KEY (source_id) REFERENCES source(id) ON DELETE RESTRICT
            );

            CREATE TABLE \"release\" (
                id TEXT PRIMARY KEY,
                book_id TEXT NOT NULL,
                title TEXT NOT NULL,
                source_id TEXT NOT NULL,
                is_preferred INTEGER NOT NULL CHECK (is_preferred IN (0, 1)),
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (book_id) REFERENCES book(id) ON DELETE CASCADE,
                FOREIGN KEY (source_id) REFERENCES source(id) ON DELETE RESTRICT
            );

            CREATE TABLE asset (
                id TEXT PRIMARY KEY,
                release_id TEXT NOT NULL,
                source_id TEXT NOT NULL,
                kind TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (release_id) REFERENCES \"release\"(id) ON DELETE CASCADE,
                FOREIGN KEY (source_id) REFERENCES source(id) ON DELETE RESTRICT
            );

            CREATE TABLE page (
                id TEXT PRIMARY KEY,
                asset_id TEXT NOT NULL,
                page_index INTEGER NOT NULL,
                resource_json TEXT NOT NULL,
                display_name TEXT NOT NULL,
                width INTEGER,
                height INTEGER,
                FOREIGN KEY (asset_id) REFERENCES asset(id) ON DELETE CASCADE
            );

            CREATE TABLE library_item (
                id TEXT PRIMARY KEY,
                series_id TEXT NOT NULL UNIQUE,
                title TEXT NOT NULL,
                favorite INTEGER NOT NULL CHECK (favorite IN (0, 1)),
                tags_json TEXT NOT NULL,
                rating REAL CHECK (rating IS NULL OR (rating >= 0 AND rating <= 5)),
                last_read_at TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (series_id) REFERENCES series(id) ON DELETE CASCADE
            );

            CREATE TABLE reading_progress (
                release_id TEXT PRIMARY KEY,
                page_id TEXT,
                page_index INTEGER NOT NULL,
                page_count INTEGER NOT NULL,
                completed INTEGER NOT NULL CHECK (completed IN (0, 1)),
                updated_at TEXT NOT NULL,
                FOREIGN KEY (release_id) REFERENCES \"release\"(id) ON DELETE CASCADE,
                FOREIGN KEY (page_id) REFERENCES page(id) ON DELETE SET NULL
            );

            CREATE INDEX idx_series_source_id ON series(source_id);
            CREATE INDEX idx_book_series_order ON book(series_id, book_index);
            CREATE INDEX idx_release_book_preferred ON \"release\"(book_id, is_preferred);
            CREATE INDEX idx_asset_release_id ON asset(release_id);
            CREATE INDEX idx_page_asset_order ON page(asset_id, page_index);
            CREATE INDEX idx_library_item_updated_at ON library_item(updated_at);
            ",
        )
        .map_err(|error| format!("Failed to create target schema v1: {error}"))
}

fn is_target_schema_v1(connection: &Connection) -> Result<bool, String> {
    Ok(schema_table_exists(connection, "series")?
        && schema_table_exists(connection, "book")?
        && schema_table_exists(connection, "release")?
        && schema_table_exists(connection, "asset")?
        && schema_column_exists(connection, "page", "asset_id")?
        && schema_column_exists(connection, "library_item", "series_id")?
        && schema_column_exists(connection, "reading_progress", "release_id")?
        && !schema_table_exists(connection, "manga")?
        && !schema_table_exists(connection, "chapter")?)
}

fn is_known_draft_schema(connection: &Connection) -> Result<bool, String> {
    Ok(schema_table_exists(connection, "source")?
        && schema_column_exists(connection, "manga", "authors_json")?
        && schema_column_exists(connection, "manga", "source_id")?
        && schema_column_exists(connection, "chapter", "manga_id")?
        && schema_column_exists(connection, "chapter", "chapter_index")?
        && schema_column_exists(connection, "page", "chapter_id")?
        && schema_column_exists(connection, "library_item", "manga_id")?
        && schema_column_exists(connection, "reading_progress", "chapter_id")?)
}

fn has_user_tables(connection: &Connection) -> Result<bool, String> {
    connection
        .query_row(
            "
            SELECT EXISTS(
                SELECT 1 FROM sqlite_master
                WHERE type = 'table'
                  AND name NOT LIKE 'sqlite_%'
            )
            ",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Failed to inspect database tables: {error}"))
}

fn schema_table_exists(connection: &Connection, table: &str) -> Result<bool, String> {
    connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
            params![table],
            |row| row.get(0),
        )
        .map_err(|error| format!("Failed to inspect table {table}: {error}"))
}

fn schema_column_exists(
    connection: &Connection,
    table: &str,
    column: &str,
) -> Result<bool, String> {
    let mut statement = connection
        .prepare(&format!("PRAGMA table_info(\"{table}\")"))
        .map_err(|error| format!("Failed to inspect columns for {table}: {error}"))?;
    let columns = statement
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(|error| format!("Failed to query columns for {table}: {error}"))?;

    for name in columns {
        if name.map_err(|error| format!("Failed to read column for {table}: {error}"))? == column {
            return Ok(true);
        }
    }

    Ok(false)
}

pub(super) fn upsert_library_snapshot(
    connection: &mut Connection,
    snapshot: &LibrarySnapshot,
) -> Result<(), String> {
    let transaction = connection
        .transaction()
        .map_err(|error| format!("Failed to start database transaction: {error}"))?;
    let identity = content_identity_from_snapshot(snapshot);

    upsert_source(&transaction, &snapshot.source)?;
    upsert_source(&transaction, &identity.series.source)?;
    upsert_series(&transaction, &identity.series)?;

    for book in &identity.books {
        upsert_source(&transaction, &book.source)?;
        upsert_book(&transaction, book)?;
    }
    for release in &identity.releases {
        upsert_source(&transaction, &release.source)?;
        upsert_release(&transaction, release)?;
    }
    for asset in &identity.assets {
        upsert_source(&transaction, &asset.source)?;
        upsert_asset(&transaction, asset)?;
    }
    for page in &snapshot.pages {
        upsert_page(&transaction, page)?;
    }
    upsert_library_item(&transaction, &snapshot.library_item)?;

    transaction
        .commit()
        .map_err(|error| format!("Failed to commit library snapshot: {error}"))
}

fn upsert_source(connection: &Connection, source: &SourceRef) -> Result<(), String> {
    connection
        .execute(
            "
            INSERT INTO source (id, kind, name)
            VALUES (?1, ?2, ?3)
            ON CONFLICT(id) DO UPDATE SET
                kind = excluded.kind,
                name = excluded.name,
                updated_at = CURRENT_TIMESTAMP
            ",
            params![source.id, source.kind, source.name],
        )
        .map(|_| ())
        .map_err(|error| format!("Failed to upsert source: {error}"))
}

fn upsert_series(connection: &Connection, series: &SeriesRecord) -> Result<(), String> {
    let authors_json = serialize_json(&series.authors)?;
    connection
        .execute(
            "
            INSERT INTO series (
                id, title, authors_json, status, source_id, created_at, updated_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ON CONFLICT(id) DO UPDATE SET
                title = excluded.title,
                authors_json = excluded.authors_json,
                status = excluded.status,
                source_id = excluded.source_id,
                updated_at = excluded.updated_at
            ",
            params![
                series.id,
                series.title,
                authors_json,
                series.status,
                series.source.id,
                series.created_at,
                series.updated_at,
            ],
        )
        .map(|_| ())
        .map_err(|error| format!("Failed to upsert series: {error}"))
}

fn upsert_book(connection: &Connection, book: &BookRecord) -> Result<(), String> {
    connection
        .execute(
            "
            INSERT INTO book (
                id, series_id, title, book_index, source_id, created_at, updated_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ON CONFLICT(id) DO UPDATE SET
                series_id = excluded.series_id,
                title = excluded.title,
                book_index = excluded.book_index,
                source_id = excluded.source_id,
                updated_at = excluded.updated_at
            ",
            params![
                book.id,
                book.series_id,
                book.title,
                book.index,
                book.source.id,
                book.created_at,
                book.updated_at,
            ],
        )
        .map(|_| ())
        .map_err(|error| format!("Failed to upsert book: {error}"))
}

fn upsert_release(connection: &Connection, release: &ReleaseRecord) -> Result<(), String> {
    connection
        .execute(
            "
            INSERT INTO \"release\" (
                id, book_id, title, source_id, is_preferred, created_at, updated_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ON CONFLICT(id) DO UPDATE SET
                book_id = excluded.book_id,
                title = excluded.title,
                source_id = excluded.source_id,
                is_preferred = excluded.is_preferred,
                updated_at = excluded.updated_at
            ",
            params![
                release.id,
                release.book_id,
                release.title,
                release.source.id,
                bool_to_i64(release.preferred),
                release.created_at,
                release.updated_at,
            ],
        )
        .map(|_| ())
        .map_err(|error| format!("Failed to upsert release: {error}"))
}

fn upsert_asset(connection: &Connection, asset: &AssetRecord) -> Result<(), String> {
    connection
        .execute(
            "
            INSERT INTO asset (id, release_id, source_id, kind, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            ON CONFLICT(id) DO UPDATE SET
                release_id = excluded.release_id,
                source_id = excluded.source_id,
                kind = excluded.kind,
                updated_at = excluded.updated_at
            ",
            params![
                asset.id,
                asset.release_id,
                asset.source.id,
                asset.kind,
                asset.created_at,
                asset.updated_at,
            ],
        )
        .map(|_| ())
        .map_err(|error| format!("Failed to upsert asset: {error}"))
}

fn upsert_page(connection: &Connection, page: &PageRecord) -> Result<(), String> {
    let resource_json = serialize_json(&page.resource)?;
    connection
        .execute(
            "
            INSERT INTO page (
                id, asset_id, page_index, resource_json, display_name, width, height
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ON CONFLICT(id) DO UPDATE SET
                asset_id = excluded.asset_id,
                page_index = excluded.page_index,
                resource_json = excluded.resource_json,
                display_name = excluded.display_name,
                width = excluded.width,
                height = excluded.height
            ",
            params![
                page.id,
                asset_id_from_chapter_id(&page.chapter_id),
                page.index,
                resource_json,
                page.display_name,
                page.width,
                page.height,
            ],
        )
        .map(|_| ())
        .map_err(|error| format!("Failed to upsert page: {error}"))
}

fn upsert_library_item(connection: &Connection, item: &LibraryItemRecord) -> Result<(), String> {
    let tags_json = serialize_json(&item.tags)?;
    connection
        .execute(
            "
            INSERT INTO library_item (
                id, series_id, title, favorite, tags_json, rating, last_read_at, created_at, updated_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            ON CONFLICT(id) DO UPDATE SET
                series_id = excluded.series_id,
                title = excluded.title,
                favorite = excluded.favorite,
                tags_json = excluded.tags_json,
                rating = excluded.rating,
                last_read_at = excluded.last_read_at,
                updated_at = excluded.updated_at
            ",
            params![
                item.id,
                series_id_from_manga_id(&item.manga_id),
                item.title,
                bool_to_i64(item.favorite),
                tags_json,
                item.rating,
                item.last_read_at,
                item.created_at,
                item.updated_at,
            ],
        )
        .map(|_| ())
        .map_err(|error| format!("Failed to upsert library item: {error}"))
}

fn get_library_snapshot(
    connection: &Connection,
    manga_id: &str,
) -> Result<Option<LibrarySnapshot>, String> {
    let series_id = series_id_from_manga_id(manga_id);
    let Some(series) = get_series(connection, &series_id)? else {
        return Ok(None);
    };
    let books = get_books(connection, &series_id)?;
    let releases = get_releases(connection, &series_id)?;
    let assets = get_assets(connection, &series_id)?;
    let mut chapters = Vec::with_capacity(books.len());
    let mut pages = Vec::new();

    for book in &books {
        let chapter_id = chapter_id_from_book_id(&book.id);
        chapters.push(ChapterRecord {
            id: chapter_id.clone(),
            manga_id: manga_id_from_series_id(&series.id),
            title: book.title.clone(),
            index: book.index,
            source: book.source.clone(),
            created_at: book.created_at.clone(),
            updated_at: book.updated_at.clone(),
        });
        pages.extend(get_pages_for_book(connection, &book.id, &chapter_id)?);
    }

    let manga = MangaRecord {
        id: manga_id_from_series_id(&series.id),
        title: series.title.clone(),
        authors: series.authors.clone(),
        status: series.status.clone(),
        source: series.source.clone(),
        created_at: series.created_at.clone(),
        updated_at: series.updated_at.clone(),
    };
    let library_item = get_library_item(connection, &series_id)?;
    let source = series.source.clone();

    Ok(Some(LibrarySnapshot {
        source,
        manga,
        chapters,
        pages,
        library_item,
        identity: Some(ContentIdentityRecord {
            series,
            books,
            releases,
            assets,
        }),
    }))
}

fn get_series(connection: &Connection, series_id: &str) -> Result<Option<SeriesRecord>, String> {
    connection
        .query_row(
            "
            SELECT
                series.id,
                series.title,
                series.authors_json,
                series.status,
                series.created_at,
                series.updated_at,
                source.id,
                source.kind,
                source.name
            FROM series
            INNER JOIN source ON source.id = series.source_id
            WHERE series.id = ?1
            ",
            params![series_id],
            |row| {
                let authors_json: String = row.get(2)?;
                Ok(SeriesRecord {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    authors: deserialize_json(&authors_json).map_err(json_error_to_sql)?,
                    status: row.get(3)?,
                    created_at: row.get(4)?,
                    updated_at: row.get(5)?,
                    source: SourceRef {
                        id: row.get(6)?,
                        kind: row.get(7)?,
                        name: row.get(8)?,
                    },
                })
            },
        )
        .optional()
        .map_err(|error| format!("Failed to read series: {error}"))
}

fn get_books(connection: &Connection, series_id: &str) -> Result<Vec<BookRecord>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                book.id,
                book.series_id,
                book.title,
                book.book_index,
                book.created_at,
                book.updated_at,
                source.id,
                source.kind,
                source.name
            FROM book
            INNER JOIN source ON source.id = book.source_id
            WHERE book.series_id = ?1
            ORDER BY book.book_index ASC, book.id ASC
            ",
        )
        .map_err(|error| format!("Failed to prepare book query: {error}"))?;
    let rows = statement
        .query_map(params![series_id], |row| {
            Ok(BookRecord {
                id: row.get(0)?,
                series_id: row.get(1)?,
                title: row.get(2)?,
                index: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
                source: SourceRef {
                    id: row.get(6)?,
                    kind: row.get(7)?,
                    name: row.get(8)?,
                },
            })
        })
        .map_err(|error| format!("Failed to read books: {error}"))?;

    collect_rows(rows, "book")
}

fn get_releases(connection: &Connection, series_id: &str) -> Result<Vec<ReleaseRecord>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                \"release\".id,
                \"release\".book_id,
                \"release\".title,
                \"release\".is_preferred,
                \"release\".created_at,
                \"release\".updated_at,
                source.id,
                source.kind,
                source.name
            FROM \"release\"
            INNER JOIN book ON book.id = \"release\".book_id
            INNER JOIN source ON source.id = \"release\".source_id
            WHERE book.series_id = ?1
            ORDER BY book.book_index ASC, \"release\".is_preferred DESC, \"release\".id ASC
            ",
        )
        .map_err(|error| format!("Failed to prepare release query: {error}"))?;
    let rows = statement
        .query_map(params![series_id], |row| {
            let preferred: i64 = row.get(3)?;
            Ok(ReleaseRecord {
                id: row.get(0)?,
                book_id: row.get(1)?,
                title: row.get(2)?,
                preferred: preferred != 0,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
                source: SourceRef {
                    id: row.get(6)?,
                    kind: row.get(7)?,
                    name: row.get(8)?,
                },
            })
        })
        .map_err(|error| format!("Failed to read releases: {error}"))?;

    collect_rows(rows, "release")
}

fn get_assets(connection: &Connection, series_id: &str) -> Result<Vec<AssetRecord>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                asset.id,
                asset.release_id,
                asset.kind,
                asset.created_at,
                asset.updated_at,
                source.id,
                source.kind,
                source.name
            FROM asset
            INNER JOIN \"release\" ON \"release\".id = asset.release_id
            INNER JOIN book ON book.id = \"release\".book_id
            INNER JOIN source ON source.id = asset.source_id
            WHERE book.series_id = ?1
            ORDER BY book.book_index ASC, asset.id ASC
            ",
        )
        .map_err(|error| format!("Failed to prepare asset query: {error}"))?;
    let rows = statement
        .query_map(params![series_id], |row| {
            Ok(AssetRecord {
                id: row.get(0)?,
                release_id: row.get(1)?,
                kind: row.get(2)?,
                created_at: row.get(3)?,
                updated_at: row.get(4)?,
                source: SourceRef {
                    id: row.get(5)?,
                    kind: row.get(6)?,
                    name: row.get(7)?,
                },
            })
        })
        .map_err(|error| format!("Failed to read assets: {error}"))?;

    collect_rows(rows, "asset")
}

fn get_pages_for_book(
    connection: &Connection,
    book_id: &str,
    chapter_id: &str,
) -> Result<Vec<PageRecord>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT
                page.id,
                page.page_index,
                page.resource_json,
                page.display_name,
                page.width,
                page.height
            FROM page
            INNER JOIN asset ON asset.id = page.asset_id
            INNER JOIN \"release\" ON \"release\".id = asset.release_id
            WHERE \"release\".book_id = ?1 AND \"release\".is_preferred = 1
            ORDER BY page.page_index ASC, page.id ASC
            ",
        )
        .map_err(|error| format!("Failed to prepare page query: {error}"))?;
    let rows = statement
        .query_map(params![book_id], |row| {
            let resource_json: String = row.get(2)?;
            Ok(PageRecord {
                id: row.get(0)?,
                chapter_id: chapter_id.to_string(),
                index: row.get(1)?,
                resource: deserialize_json(&resource_json).map_err(json_error_to_sql)?,
                display_name: row.get(3)?,
                width: row.get(4)?,
                height: row.get(5)?,
            })
        })
        .map_err(|error| format!("Failed to read pages: {error}"))?;

    collect_rows(rows, "page")
}

fn get_library_item(connection: &Connection, series_id: &str) -> Result<LibraryItemRecord, String> {
    connection
        .query_row(
            "
            SELECT id, series_id, title, favorite, tags_json, rating, last_read_at, created_at, updated_at
            FROM library_item
            WHERE series_id = ?1
            ",
            params![series_id],
            |row| {
                let tags_json: String = row.get(4)?;
                let favorite: i64 = row.get(3)?;
                let stored_series_id: String = row.get(1)?;
                Ok(LibraryItemRecord {
                    id: row.get(0)?,
                    manga_id: manga_id_from_series_id(&stored_series_id),
                    title: row.get(2)?,
                    favorite: favorite != 0,
                    tags: deserialize_json(&tags_json).map_err(json_error_to_sql)?,
                    rating: row.get(5)?,
                    last_read_at: row.get(6)?,
                    created_at: row.get(7)?,
                    updated_at: row.get(8)?,
                })
            },
        )
        .map_err(|error| format!("Failed to read library item: {error}"))
}

fn list_library_items(connection: &Connection) -> Result<Vec<LibraryItemRecord>, String> {
    let mut statement = connection
        .prepare(
            "
            SELECT id, series_id, title, favorite, tags_json, rating, last_read_at, created_at, updated_at
            FROM library_item
            ORDER BY updated_at DESC, title ASC
            ",
        )
        .map_err(|error| format!("Failed to prepare library item query: {error}"))?;
    let rows = statement
        .query_map([], |row| {
            let tags_json: String = row.get(4)?;
            let favorite: i64 = row.get(3)?;
            let series_id: String = row.get(1)?;
            Ok(LibraryItemRecord {
                id: row.get(0)?,
                manga_id: manga_id_from_series_id(&series_id),
                title: row.get(2)?,
                favorite: favorite != 0,
                tags: deserialize_json(&tags_json).map_err(json_error_to_sql)?,
                rating: row.get(5)?,
                last_read_at: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
            })
        })
        .map_err(|error| format!("Failed to read library items: {error}"))?;

    collect_rows(rows, "library item")
}

fn upsert_reading_progress(
    connection: &mut Connection,
    progress: &ReadingProgressRecord,
) -> Result<(), String> {
    let transaction = connection
        .transaction()
        .map_err(|error| format!("Failed to start database transaction: {error}"))?;

    transaction
        .execute(
            "
            INSERT INTO reading_progress (
                release_id, page_id, page_index, page_count, completed, updated_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            ON CONFLICT(release_id) DO UPDATE SET
                page_id = excluded.page_id,
                page_index = excluded.page_index,
                page_count = excluded.page_count,
                completed = excluded.completed,
                updated_at = excluded.updated_at
            ",
            params![
                release_id_from_chapter_id(&progress.chapter_id),
                progress.page_id,
                progress.page_index,
                progress.page_count,
                bool_to_i64(progress.completed),
                progress.updated_at,
            ],
        )
        .map_err(|error| format!("Failed to upsert reading progress: {error}"))?;

    transaction
        .commit()
        .map_err(|error| format!("Failed to commit reading progress: {error}"))
}

fn get_reading_progress(
    connection: &Connection,
    chapter_id: &str,
) -> Result<Option<ReadingProgressRecord>, String> {
    connection
        .query_row(
            "
            SELECT page_id, page_index, page_count, completed, updated_at
            FROM reading_progress
            WHERE release_id = ?1
            ",
            params![release_id_from_chapter_id(chapter_id)],
            |row| {
                let completed: i64 = row.get(3)?;
                Ok(ReadingProgressRecord {
                    chapter_id: chapter_id.to_string(),
                    page_id: row.get(0)?,
                    page_index: row.get(1)?,
                    page_count: row.get(2)?,
                    completed: completed != 0,
                    updated_at: row.get(4)?,
                })
            },
        )
        .optional()
        .map_err(|error| format!("Failed to read reading progress: {error}"))
}

pub(super) fn content_identity_from_snapshot(snapshot: &LibrarySnapshot) -> ContentIdentityRecord {
    let series = SeriesRecord {
        id: series_id_from_manga_id(&snapshot.manga.id),
        title: snapshot.manga.title.clone(),
        authors: snapshot.manga.authors.clone(),
        status: snapshot.manga.status.clone(),
        source: snapshot.manga.source.clone(),
        created_at: snapshot.manga.created_at.clone(),
        updated_at: snapshot.manga.updated_at.clone(),
    };
    let books = snapshot
        .chapters
        .iter()
        .map(|chapter| BookRecord {
            id: book_id_from_chapter_id(&chapter.id),
            series_id: series.id.clone(),
            title: chapter.title.clone(),
            index: chapter.index,
            source: chapter.source.clone(),
            created_at: chapter.created_at.clone(),
            updated_at: chapter.updated_at.clone(),
        })
        .collect();
    let releases = snapshot
        .chapters
        .iter()
        .map(|chapter| ReleaseRecord {
            id: release_id_from_chapter_id(&chapter.id),
            book_id: book_id_from_chapter_id(&chapter.id),
            title: chapter.title.clone(),
            source: chapter.source.clone(),
            preferred: true,
            created_at: chapter.created_at.clone(),
            updated_at: chapter.updated_at.clone(),
        })
        .collect();
    let assets = snapshot
        .chapters
        .iter()
        .map(|chapter| AssetRecord {
            id: asset_id_from_chapter_id(&chapter.id),
            release_id: release_id_from_chapter_id(&chapter.id),
            source: chapter.source.clone(),
            kind: asset_kind_from_source_kind(&chapter.source.kind).to_string(),
            created_at: chapter.created_at.clone(),
            updated_at: chapter.updated_at.clone(),
        })
        .collect();

    ContentIdentityRecord {
        series,
        books,
        releases,
        assets,
    }
}

fn series_id_from_manga_id(manga_id: &str) -> String {
    compatibility_id(manga_id, "manga:", "series:", "series:legacy:", "")
}

fn manga_id_from_series_id(series_id: &str) -> String {
    compatibility_id(series_id, "series:", "manga:", "manga:legacy:", "")
}

fn book_id_from_chapter_id(chapter_id: &str) -> String {
    compatibility_id(chapter_id, "chapter:", "book:", "book:legacy:", "")
}

fn chapter_id_from_book_id(book_id: &str) -> String {
    compatibility_id(book_id, "book:", "chapter:", "chapter:legacy:", "")
}

fn release_id_from_chapter_id(chapter_id: &str) -> String {
    compatibility_id(
        chapter_id,
        "chapter:",
        "release:",
        "release:legacy:",
        ":default",
    )
}

fn asset_id_from_chapter_id(chapter_id: &str) -> String {
    compatibility_id(
        chapter_id,
        "chapter:",
        "asset:",
        "asset:legacy:",
        ":default",
    )
}

fn asset_kind_from_source_kind(source_kind: &str) -> &'static str {
    match source_kind {
        "local-folder" => "folder",
        "local-archive" => "archive",
        "generated" => "generated",
        _ => "remote",
    }
}

fn compatibility_id(
    legacy_id: &str,
    legacy_prefix: &str,
    target_prefix: &str,
    fallback_prefix: &str,
    suffix: &str,
) -> String {
    legacy_id.strip_prefix(legacy_prefix).map_or_else(
        || format!("{fallback_prefix}{legacy_id}{suffix}"),
        |identity| format!("{target_prefix}{identity}{suffix}"),
    )
}

fn serialize_json<T: Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_string(value).map_err(|error| format!("Failed to serialize JSON field: {error}"))
}

fn deserialize_json<T: for<'de> Deserialize<'de>>(value: &str) -> Result<T, serde_json::Error> {
    serde_json::from_str(value)
}

fn json_error_to_sql(error: serde_json::Error) -> rusqlite::Error {
    rusqlite::Error::ToSqlConversionFailure(Box::new(error))
}

fn collect_rows<T>(
    rows: rusqlite::MappedRows<'_, impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<T>>,
    label: &str,
) -> Result<Vec<T>, String> {
    rows.collect::<rusqlite::Result<Vec<T>>>()
        .map_err(|error| format!("Failed to collect {label} rows: {error}"))
}

fn bool_to_i64(value: bool) -> i64 {
    if value {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initializes_schema_once() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let path = temp_dir.path().join("library.sqlite3");

        let first = initialize_database(&path).expect("first init");
        let second = initialize_database(&path).expect("second init");

        assert_eq!(first.schema_version, 1);
        assert_eq!(second.schema_version, 1);
        assert!(path.exists());
    }

    #[test]
    fn replaces_the_known_draft_schema_instead_of_migrating_its_data() {
        let connection = Connection::open_in_memory().expect("database");
        apply_known_draft_schema(&connection);
        insert_v1_fixture(&connection);

        ensure_schema(&connection).expect("draft reset");

        assert_eq!(current_schema_version(&connection).expect("version"), 1);
        assert!(!table_exists(&connection, "manga"));
        assert!(!table_exists(&connection, "chapter"));
        assert_eq!(table_count(&connection, "series"), 0);
        assert_eq!(table_count(&connection, "book"), 0);
        assert_eq!(table_count(&connection, "release"), 0);
        assert_eq!(table_count(&connection, "asset"), 0);
    }

    #[test]
    fn target_schema_v1_does_not_create_legacy_content_tables() {
        let connection = Connection::open_in_memory().expect("database");

        ensure_schema(&connection).expect("target schema");

        assert_eq!(current_schema_version(&connection).expect("version"), 1);
        assert!(!table_exists(&connection, "manga"));
        assert!(!table_exists(&connection, "chapter"));
        assert!(table_exists(&connection, "series"));
        assert!(table_exists(&connection, "book"));
        assert!(table_exists(&connection, "release"));
        assert!(table_exists(&connection, "asset"));
    }

    #[test]
    fn refuses_to_delete_an_unknown_database_schema() {
        let connection = Connection::open_in_memory().expect("database");
        connection
            .execute_batch(
                "
                CREATE TABLE external_data (value TEXT NOT NULL);
                INSERT INTO external_data (value) VALUES ('keep me');
                ",
            )
            .expect("unknown schema fixture");

        let error = ensure_schema(&connection).expect_err("unknown schema must be rejected");

        assert!(error.contains("Unsupported database schema"));
        assert_eq!(current_schema_version(&connection).expect("version"), 0);
        assert!(table_exists(&connection, "external_data"));
        assert_eq!(table_count(&connection, "external_data"), 1);
    }

    #[test]
    fn refuses_to_reset_an_unknown_table_named_manga() {
        let connection = Connection::open_in_memory().expect("database");
        connection
            .execute_batch(
                "
                CREATE TABLE manga (value TEXT NOT NULL);
                INSERT INTO manga (value) VALUES ('keep me');
                PRAGMA user_version = 1;
                ",
            )
            .expect("unknown manga fixture");

        let error = ensure_schema(&connection).expect_err("foreign manga table must be rejected");

        assert!(error.contains("Unsupported database schema"));
        assert_eq!(current_schema_version(&connection).expect("version"), 1);
        assert_eq!(table_count(&connection, "manga"), 1);
        assert!(!table_exists(&connection, "series"));
    }

    #[test]
    fn upserts_and_reads_library_snapshot() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let path = temp_dir.path().join("library.sqlite3");
        let mut connection = open_database(&path).expect("database");
        let snapshot = fixture_snapshot();

        upsert_library_snapshot(&mut connection, &snapshot).expect("upsert snapshot");
        let stored = get_library_snapshot(&connection, "manga:one")
            .expect("read snapshot")
            .expect("snapshot exists");

        assert_eq!(stored, snapshot);
    }

    #[test]
    fn writes_only_the_target_hierarchy() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let path = temp_dir.path().join("library.sqlite3");
        let mut connection = open_database(&path).expect("database");
        let snapshot = fixture_snapshot();

        upsert_library_snapshot(&mut connection, &snapshot).expect("upsert snapshot");

        assert_eq!(table_count(&connection, "series"), 1);
        assert_eq!(table_count(&connection, "book"), 1);
        assert_eq!(table_count(&connection, "release"), 1);
        assert_eq!(table_count(&connection, "asset"), 1);
        assert!(!table_exists(&connection, "manga"));
        assert!(!table_exists(&connection, "chapter"));
        assert_eq!(
            connection
                .query_row(
                    "SELECT asset_id FROM page WHERE id = 'page:one'",
                    [],
                    |row| row.get::<_, String>(0),
                )
                .expect("page asset"),
            "asset:one:default"
        );
        assert_eq!(
            connection
                .query_row(
                    "SELECT series_id FROM library_item WHERE id = 'library-item:one'",
                    [],
                    |row| row.get::<_, String>(0),
                )
                .expect("library series"),
            "series:one"
        );
        assert_eq!(
            connection
                .query_row(
                    "SELECT kind FROM asset WHERE id = 'asset:one:default'",
                    [],
                    |row| { row.get::<_, String>(0) }
                )
                .expect("asset kind"),
            "folder"
        );
    }

    #[test]
    fn upserts_and_reads_reading_progress() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let path = temp_dir.path().join("library.sqlite3");
        let mut connection = open_database(&path).expect("database");
        let snapshot = fixture_snapshot();
        upsert_library_snapshot(&mut connection, &snapshot).expect("upsert snapshot");
        let progress = ReadingProgressRecord {
            chapter_id: "chapter:one".to_string(),
            page_id: Some("page:one".to_string()),
            page_index: 0,
            page_count: 1,
            completed: false,
            updated_at: "2026-06-13T12:00:00Z".to_string(),
        };

        upsert_reading_progress(&mut connection, &progress).expect("upsert progress");
        let stored = get_reading_progress(&connection, "chapter:one")
            .expect("read progress")
            .expect("progress exists");

        assert_eq!(stored, progress);
        assert_eq!(
            connection
                .query_row(
                    "SELECT release_id FROM reading_progress WHERE release_id = 'release:one:default'",
                    [],
                    |row| row.get::<_, String>(0),
                )
                .expect("progress release"),
            "release:one:default"
        );
    }

    #[test]
    fn lists_library_items() {
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let path = temp_dir.path().join("library.sqlite3");
        let mut connection = open_database(&path).expect("database");
        let snapshot = fixture_snapshot();

        upsert_library_snapshot(&mut connection, &snapshot).expect("upsert snapshot");
        let items = list_library_items(&connection).expect("list items");

        assert_eq!(items, vec![snapshot.library_item]);
    }

    fn apply_known_draft_schema(connection: &Connection) {
        connection
            .execute_batch(
                "
                CREATE TABLE source (
                    id TEXT PRIMARY KEY,
                    kind TEXT NOT NULL,
                    name TEXT NOT NULL,
                    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
                );
                CREATE TABLE manga (
                    id TEXT PRIMARY KEY,
                    title TEXT NOT NULL,
                    authors_json TEXT NOT NULL,
                    status TEXT NOT NULL,
                    source_id TEXT NOT NULL,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (source_id) REFERENCES source(id) ON DELETE RESTRICT
                );
                CREATE TABLE chapter (
                    id TEXT PRIMARY KEY,
                    manga_id TEXT NOT NULL,
                    title TEXT NOT NULL,
                    chapter_index INTEGER NOT NULL,
                    source_id TEXT NOT NULL,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (manga_id) REFERENCES manga(id) ON DELETE CASCADE,
                    FOREIGN KEY (source_id) REFERENCES source(id) ON DELETE RESTRICT
                );
                CREATE TABLE page (
                    id TEXT PRIMARY KEY,
                    chapter_id TEXT NOT NULL,
                    page_index INTEGER NOT NULL,
                    resource_json TEXT NOT NULL,
                    display_name TEXT NOT NULL,
                    width INTEGER,
                    height INTEGER,
                    FOREIGN KEY (chapter_id) REFERENCES chapter(id) ON DELETE CASCADE
                );
                CREATE TABLE library_item (
                    id TEXT PRIMARY KEY,
                    manga_id TEXT NOT NULL UNIQUE,
                    title TEXT NOT NULL,
                    favorite INTEGER NOT NULL CHECK (favorite IN (0, 1)),
                    tags_json TEXT NOT NULL,
                    rating REAL,
                    last_read_at TEXT,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (manga_id) REFERENCES manga(id) ON DELETE CASCADE
                );
                CREATE TABLE reading_progress (
                    chapter_id TEXT PRIMARY KEY,
                    page_id TEXT,
                    page_index INTEGER NOT NULL,
                    page_count INTEGER NOT NULL,
                    completed INTEGER NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (chapter_id) REFERENCES chapter(id) ON DELETE CASCADE,
                    FOREIGN KEY (page_id) REFERENCES page(id) ON DELETE SET NULL
                );
                PRAGMA user_version = 1;
                ",
            )
            .expect("known draft schema");
    }

    fn insert_v1_fixture(connection: &Connection) {
        let snapshot = fixture_snapshot();
        let chapter = &snapshot.chapters[0];
        let page = &snapshot.pages[0];
        let item = &snapshot.library_item;

        connection
            .execute(
                "INSERT INTO source (id, kind, name) VALUES (?1, ?2, ?3)",
                params![
                    snapshot.source.id,
                    snapshot.source.kind,
                    snapshot.source.name
                ],
            )
            .expect("source");
        connection
            .execute(
                "
                INSERT INTO manga (id, title, authors_json, status, source_id, created_at, updated_at)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                ",
                params![
                    snapshot.manga.id,
                    snapshot.manga.title,
                    serialize_json(&snapshot.manga.authors).expect("authors"),
                    snapshot.manga.status,
                    snapshot.manga.source.id,
                    snapshot.manga.created_at,
                    snapshot.manga.updated_at,
                ],
            )
            .expect("manga");
        connection
            .execute(
                "
                INSERT INTO chapter (id, manga_id, title, chapter_index, source_id, created_at, updated_at)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                ",
                params![
                    chapter.id,
                    chapter.manga_id,
                    chapter.title,
                    chapter.index,
                    chapter.source.id,
                    chapter.created_at,
                    chapter.updated_at,
                ],
            )
            .expect("chapter");
        connection
            .execute(
                "
                INSERT INTO page (id, chapter_id, page_index, resource_json, display_name, width, height)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                ",
                params![
                    page.id,
                    page.chapter_id,
                    page.index,
                    serialize_json(&page.resource).expect("resource"),
                    page.display_name,
                    page.width,
                    page.height,
                ],
            )
            .expect("page");
        connection
            .execute(
                "
                INSERT INTO library_item (
                    id, manga_id, title, favorite, tags_json, rating, last_read_at, created_at, updated_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                ",
                params![
                    item.id,
                    item.manga_id,
                    item.title,
                    bool_to_i64(item.favorite),
                    serialize_json(&item.tags).expect("tags"),
                    item.rating,
                    item.last_read_at,
                    item.created_at,
                    item.updated_at,
                ],
            )
            .expect("library item");
        connection
            .execute(
                "
                INSERT INTO reading_progress (
                    chapter_id, page_id, page_index, page_count, completed, updated_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                ",
                params![
                    chapter.id,
                    page.id,
                    page.index,
                    1,
                    0,
                    snapshot.manga.updated_at,
                ],
            )
            .expect("reading progress");
    }

    fn table_count(connection: &Connection, table: &str) -> i64 {
        connection
            .query_row(&format!("SELECT COUNT(*) FROM \"{table}\""), [], |row| {
                row.get(0)
            })
            .expect("table count")
    }

    fn table_exists(connection: &Connection, table: &str) -> bool {
        connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
                params![table],
                |row| row.get(0),
            )
            .expect("table exists")
    }

    fn fixture_snapshot() -> LibrarySnapshot {
        let source = SourceRef {
            id: "source:local".to_string(),
            kind: "local-folder".to_string(),
            name: "Local".to_string(),
        };
        let created_at = "2026-06-13T12:00:00Z".to_string();

        let mut snapshot = LibrarySnapshot {
            source: source.clone(),
            manga: MangaRecord {
                id: "manga:one".to_string(),
                title: "One".to_string(),
                authors: vec!["A. Writer".to_string()],
                status: "ongoing".to_string(),
                source: source.clone(),
                created_at: created_at.clone(),
                updated_at: created_at.clone(),
            },
            chapters: vec![ChapterRecord {
                id: "chapter:one".to_string(),
                manga_id: "manga:one".to_string(),
                title: "Chapter 1".to_string(),
                index: 0,
                source: source.clone(),
                created_at: created_at.clone(),
                updated_at: created_at.clone(),
            }],
            pages: vec![PageRecord {
                id: "page:one".to_string(),
                chapter_id: "chapter:one".to_string(),
                index: 0,
                resource: PageResource {
                    kind: "file".to_string(),
                    path: Some("D:/library/one/001.png".to_string()),
                    archive_path: None,
                    entry_path: None,
                    url: None,
                    key: None,
                },
                display_name: "001.png".to_string(),
                width: Some(1200),
                height: Some(1800),
            }],
            library_item: LibraryItemRecord {
                id: "library-item:one".to_string(),
                manga_id: "manga:one".to_string(),
                title: "One".to_string(),
                favorite: true,
                tags: vec!["demo".to_string()],
                rating: Some(4.5),
                last_read_at: None,
                created_at: created_at.clone(),
                updated_at: created_at,
            },
            identity: None,
        };
        snapshot.identity = Some(content_identity_from_snapshot(&snapshot));
        snapshot
    }
}
