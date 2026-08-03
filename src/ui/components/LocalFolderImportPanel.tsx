import { Button, Input, Label, TextField } from "@heroui/react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ChapterId, LibraryItem, MangaId } from "../../core/library";
import type { ReadingProgress } from "../../core/reader";
import type { LibrarySnapshot, LibraryStorageStore } from "../../core/storage";
import { createTauriLibraryStorageStore } from "../../infrastructure/storage/tauriLibraryStorageStore";
import { Library } from "./Library";
import { Reader } from "./Reader";

type ImportStatus = "idle" | "selecting" | "importing" | "success" | "error";

type SelectFolder = () => Promise<string | null>;
type ImportLocalFolder = (path: string) => Promise<LibrarySnapshot>;
type ListLibraryItems = () => Promise<readonly LibraryItem[]>;
type GetLibrarySnapshot = (mangaId: MangaId) => Promise<LibrarySnapshot | null>;
type GetReadingProgress = (chapterId: ChapterId) => Promise<ReadingProgress | null>;
type SaveReadingProgress = (progress: ReadingProgress) => Promise<ReadingProgress>;
type CreatePageImageSrc = (path: string) => string;

type LocalFolderImportPanelProps = {
  createPageImageSrc?: CreatePageImageSrc;
  getLibrarySnapshot?: GetLibrarySnapshot;
  getReadingProgress?: GetReadingProgress;
  importLocalFolder?: ImportLocalFolder;
  listLibraryItems?: ListLibraryItems;
  saveReadingProgress?: SaveReadingProgress;
  selectFolder?: SelectFolder;
};

const defaultSelectFolder: SelectFolder = async () => {
  const selected = await open({
    directory: true,
    multiple: false,
    title: "Import local folder",
  });

  return typeof selected === "string" ? selected : null;
};

const createImportLocalFolder = (store: LibraryStorageStore): ImportLocalFolder => {
  return (path: string) => store.importLocalFolder(path);
};

const createListLibraryItems = (store: LibraryStorageStore): ListLibraryItems => {
  return () => store.listLibraryItems();
};

const createGetLibrarySnapshot = (store: LibraryStorageStore): GetLibrarySnapshot => {
  return (mangaId: MangaId) => store.getLibrarySnapshot(mangaId);
};

const createGetReadingProgress = (store: LibraryStorageStore): GetReadingProgress => {
  return (chapterId: ChapterId) => store.getReadingProgress(chapterId);
};

const createSaveReadingProgress = (store: LibraryStorageStore): SaveReadingProgress => {
  return (progress: ReadingProgress) => store.saveReadingProgress(progress);
};

const defaultStore = createTauriLibraryStorageStore();
const defaultImportLocalFolder = createImportLocalFolder(defaultStore);
const defaultListLibraryItems = createListLibraryItems(defaultStore);
const defaultGetLibrarySnapshot = createGetLibrarySnapshot(defaultStore);
const defaultGetReadingProgress = createGetReadingProgress(defaultStore);
const defaultSaveReadingProgress = createSaveReadingProgress(defaultStore);

export function LocalFolderImportPanel({
  createPageImageSrc = convertFileSrc,
  getLibrarySnapshot = defaultGetLibrarySnapshot,
  getReadingProgress = defaultGetReadingProgress,
  importLocalFolder = defaultImportLocalFolder,
  listLibraryItems = defaultListLibraryItems,
  saveReadingProgress = defaultSaveReadingProgress,
  selectFolder = defaultSelectFolder,
}: LocalFolderImportPanelProps) {
  const { t } = useTranslation();
  const [status, setStatus] = useState<ImportStatus>("idle");
  const [snapshot, setSnapshot] = useState<LibrarySnapshot | null>(null);
  const [selectedMangaId, setSelectedMangaId] = useState<MangaId | null>(null);
  const [items, setItems] = useState<readonly LibraryItem[]>([]);
  const [query, setQuery] = useState("");
  const [manualPath, setManualPath] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [isReaderOpen, setIsReaderOpen] = useState(false);
  const [readerProgress, setReaderProgress] = useState<ReadingProgress | null>(null);
  const [readerError, setReaderError] = useState<string | null>(null);

  const isBusy = status === "selecting" || status === "importing";
  const readerChapter = snapshot?.chapters[0] ?? null;
  const readerPages =
    readerChapter === null
      ? []
      : (snapshot?.pages.filter((page) => page.chapterId === readerChapter.id) ?? []);
  const normalizedQuery = query.trim().toLocaleLowerCase();
  const visibleItems =
    normalizedQuery.length === 0
      ? items
      : items.filter((item) => item.title.toLocaleLowerCase().includes(normalizedQuery));

  useEffect(() => {
    let isMounted = true;

    void listLibraryItems()
      .then((loadedItems) => {
        if (isMounted) {
          setItems(loadedItems);
        }
      })
      .catch((cause) => {
        if (isMounted) {
          setError(cause instanceof Error ? cause.message : t("import.errorFallback"));
        }
      });

    return () => {
      isMounted = false;
    };
  }, [listLibraryItems, t]);

  const handleImport = async () => {
    setStatus("selecting");
    setError(null);

    try {
      const trimmedPath = manualPath.trim();
      const selectedPath = trimmedPath.length > 0 ? trimmedPath : await selectFolder();

      if (selectedPath === null) {
        setStatus("idle");
        return;
      }

      setStatus("importing");
      const importedSnapshot = await importLocalFolder(selectedPath);

      setSnapshot(importedSnapshot);
      setSelectedMangaId(importedSnapshot.manga.id);
      setIsReaderOpen(false);
      setReaderProgress(null);
      setReaderError(null);
      setItems(await listLibraryItems());
      setStatus("success");
    } catch (cause) {
      setStatus("error");
      setError(cause instanceof Error ? cause.message : t("import.errorFallback"));
    }
  };

  const handleOpenItem = async (item: LibraryItem) => {
    setError(null);
    setSelectedMangaId(item.mangaId);
    setIsReaderOpen(false);
    setReaderProgress(null);

    try {
      const loadedSnapshot = await getLibrarySnapshot(item.mangaId);
      setSnapshot(loadedSnapshot);
      setReaderError(null);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : t("library.detailError"));
    }
  };

  const handleOpenReader = async () => {
    if (readerChapter === null || readerPages.length === 0) {
      setReaderError(t("reader.empty"));
      return;
    }

    try {
      setReaderProgress(await getReadingProgress(readerChapter.id));
      setReaderError(null);
      setIsReaderOpen(true);
    } catch (cause) {
      setReaderError(cause instanceof Error ? cause.message : t("reader.progressError"));
    }
  };

  const handleProgressChange = async (progress: ReadingProgress) => {
    try {
      setReaderProgress(await saveReadingProgress(progress));
      setReaderError(null);
    } catch (cause) {
      setReaderError(cause instanceof Error ? cause.message : t("reader.progressError"));
    }
  };

  if (isReaderOpen && readerChapter !== null) {
    return (
      <Reader.Root
        aria-labelledby="local-reader-title"
        chapterId={readerChapter.id}
        className="reader-workspace"
        createPageImageSrc={createPageImageSrc}
        data-layout="immersive-reader"
        initialProgress={readerProgress}
        key={readerChapter.id}
        onClose={() => setIsReaderOpen(false)}
        onProgressChange={handleProgressChange}
        pages={readerPages}
      >
        <Reader.Header className="reader-toolbar">
          <div className="reader-heading">
            <Reader.Close className="reader-close" size="sm">
              {t("reader.back")}
            </Reader.Close>
            <div className="reader-heading-copy">
              <Reader.Title id="local-reader-title">{snapshot?.manga.title}</Reader.Title>
              <Reader.Counter>
                {({ current, total }) => t("reader.pageCounter", { current, total })}
              </Reader.Counter>
            </div>
          </div>
          <span className="reader-mode-label">{t("reader.immersiveMode")}</span>
        </Reader.Header>
        <Reader.Viewport>
          {readerError === null ? null : (
            <Reader.Status aria-live="polite" className="reader-error">
              {readerError}
            </Reader.Status>
          )}
          <Reader.Page
            className="reader-image"
            unsupportedMessage={t("reader.unsupportedResource")}
          />
        </Reader.Viewport>
        <div className="reader-footer" data-slot="reader-footer">
          <Reader.Controls aria-label={t("reader.navigation")} className="reader-actions">
            <Reader.Previous className="secondary-action">{t("reader.previous")}</Reader.Previous>
            <Reader.Next className="secondary-action">
              <Reader.Separator />
              {t("reader.next")}
            </Reader.Next>
          </Reader.Controls>
          <Reader.Counter className="reader-footer-counter">
            {({ current, total }) => t("reader.pageCounter", { current, total })}
          </Reader.Counter>
        </div>
      </Reader.Root>
    );
  }

  return (
    <Library.Root aria-label={t("library.label")}>
      <Library.Rail aria-label={t("library.navigation")}>
        <Button
          aria-label={t("library.title")}
          className="library-rail-button"
          data-active="true"
          isIconOnly
          size="sm"
          variant="ghost"
        >
          <span aria-hidden="true">库</span>
        </Button>
        <Button
          aria-label={t("library.recent")}
          className="library-rail-button"
          isDisabled
          isIconOnly
          size="sm"
          variant="ghost"
        >
          <span aria-hidden="true">续</span>
        </Button>
        <Button
          aria-label={t("library.tags")}
          className="library-rail-button"
          isDisabled
          isIconOnly
          size="sm"
          variant="ghost"
        >
          <span aria-hidden="true">签</span>
        </Button>
      </Library.Rail>

      <Library.Main aria-labelledby="local-library-title">
        <Library.Toolbar>
          <div className="library-heading">
            <p className="eyebrow">{t("import.eyebrow")}</p>
            <h1 id="local-library-title">{t("library.title")}</h1>
          </div>
          <div className="library-toolbar-actions">
            <TextField
              aria-label={t("library.search")}
              className="library-search"
              name="librarySearch"
              onChange={setQuery}
              value={query}
            >
              <Label className="sr-only">{t("library.search")}</Label>
              <Input placeholder={t("library.searchPlaceholder")} variant="secondary" />
            </TextField>
            <TextField
              className="path-field"
              name="folderPath"
              onChange={setManualPath}
              value={manualPath}
            >
              <Label className="sr-only">{t("import.pathLabel")}</Label>
              <Input placeholder={t("import.pathPlaceholder")} variant="secondary" />
            </TextField>
            <Button
              className="primary-action"
              isDisabled={isBusy}
              onPress={() => void handleImport()}
            >
              {isBusy ? t("import.busy") : t("import.action")}
            </Button>
          </div>
        </Library.Toolbar>

        <output aria-live="polite" className="import-status library-status">
          {status === "success" && snapshot !== null
            ? t("import.success", {
                count: snapshot.pages.length,
                title: snapshot.manga.title,
              })
            : null}
          {status === "error" ? (error ?? t("import.errorFallback")) : null}
        </output>

        <Library.Grid>
          {visibleItems.length > 0 ? (
            <ul>
              {visibleItems.map((item) => (
                <li data-selected={selectedMangaId === item.mangaId} key={item.id}>
                  <Button
                    aria-label={t("library.openItem", { title: item.title })}
                    className="library-card"
                    onPress={() => void handleOpenItem(item)}
                    variant="ghost"
                  >
                    <span aria-hidden="true" className="library-card-cover">
                      {item.title.slice(0, 1).toUpperCase()}
                    </span>
                    <span className="library-card-copy">
                      <strong>{item.title}</strong>
                      <small>{t("library.itemMeta", { updatedAt: item.updatedAt })}</small>
                    </span>
                  </Button>
                </li>
              ))}
            </ul>
          ) : (
            <div className="library-empty-state">
              <span aria-hidden="true">墨</span>
              <h2>{query.trim().length > 0 ? t("library.noResults") : t("library.emptyTitle")}</h2>
              <p>{query.trim().length > 0 ? t("library.noResultsHint") : t("library.empty")}</p>
            </div>
          )}
        </Library.Grid>
      </Library.Main>

      <Library.Inspector aria-label={t("library.contentLabel")}>
        {snapshot !== null ? (
          <article className="library-detail" data-slot="library-detail">
            <div aria-hidden="true" className="library-cover-placeholder">
              {snapshot.manga.title.slice(0, 1).toUpperCase()}
            </div>
            <p className="eyebrow">{t("library.localFolder")}</p>
            <h2>{snapshot.manga.title}</h2>
            <p className="library-ready-copy">
              {t("library.readyToRead", { count: snapshot.pages.length })}
            </p>
            <dl>
              <div>
                <dt>{t("library.chapters")}</dt>
                <dd>{snapshot.chapters.length}</dd>
              </div>
              <div>
                <dt>{t("library.pages")}</dt>
                <dd>{snapshot.pages.length}</dd>
              </div>
            </dl>
            <section className="library-tag-preview" aria-label={t("library.tags")}>
              {snapshot.libraryItem.tags.length > 0 ? (
                snapshot.libraryItem.tags.map((tag) => <span key={tag}>{tag}</span>)
              ) : (
                <small>{t("library.noTags")}</small>
              )}
            </section>
            <Button
              className="primary-action reader-open-action"
              fullWidth
              isDisabled={snapshot.pages.length === 0}
              onPress={() => void handleOpenReader()}
            >
              {t("reader.open")}
            </Button>
          </article>
        ) : (
          <div className="library-inspector-empty">
            <span aria-hidden="true">i</span>
            <p>{t("library.emptyDescription")}</p>
          </div>
        )}
      </Library.Inspector>
    </Library.Root>
  );
}
