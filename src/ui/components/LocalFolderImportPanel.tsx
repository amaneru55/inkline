import { Button, Input, Label, TextField } from "@heroui/react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ChapterId, LibraryItem, MangaId } from "../../core/library";
import type { ReadingProgress } from "../../core/reader";
import type { LibrarySnapshot, LibraryStorageStore } from "../../core/storage";
import { createTauriLibraryStorageStore } from "../../infrastructure/storage/tauriLibraryStorageStore";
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

  return (
    <section className="import-panel" aria-labelledby="local-import-title">
      <div>
        <p className="eyebrow">{t("import.eyebrow")}</p>
        <h2 id="local-import-title">{t("import.title")}</h2>
        <p>{t("import.description")}</p>
      </div>

      <div className="import-actions">
        <TextField
          className="path-field"
          fullWidth
          name="folderPath"
          onChange={setManualPath}
          value={manualPath}
        >
          <Label>{t("import.pathLabel")}</Label>
          <Input placeholder={t("import.pathPlaceholder")} variant="secondary" />
        </TextField>
        <Button className="primary-action" isDisabled={isBusy} onPress={() => void handleImport()}>
          {isBusy ? t("import.busy") : t("import.action")}
        </Button>
        <output aria-live="polite" className="import-status">
          {status === "success" && snapshot !== null
            ? t("import.success", {
                count: snapshot.pages.length,
                title: snapshot.manga.title,
              })
            : null}
          {status === "error" ? (error ?? t("import.errorFallback")) : null}
        </output>
      </div>

      <section className="library-preview" aria-labelledby="local-library-title">
        <h3 id="local-library-title">{t("library.title")}</h3>
        {items.length > 0 ? (
          <ul>
            {items.map((item) => (
              <li data-selected={selectedMangaId === item.mangaId} key={item.id}>
                <div>
                  <strong>{item.title}</strong>
                  <span>{t("library.itemMeta", { updatedAt: item.updatedAt })}</span>
                </div>
                <Button
                  className="secondary-action"
                  onPress={() => void handleOpenItem(item)}
                  size="sm"
                >
                  {t("library.open")}
                </Button>
              </li>
            ))}
          </ul>
        ) : (
          <p>{t("library.empty")}</p>
        )}
      </section>

      {snapshot !== null ? (
        <section className="library-detail" aria-labelledby="local-library-detail-title">
          <h3 id="local-library-detail-title">{snapshot.manga.title}</h3>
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
          <ol>
            {snapshot.pages.slice(0, 5).map((page) => (
              <li key={page.id}>{page.displayName}</li>
            ))}
          </ol>
          <Button
            className="primary-action reader-open-action"
            isDisabled={snapshot.pages.length === 0}
            onPress={() => void handleOpenReader()}
          >
            {t("reader.open")}
          </Button>
        </section>
      ) : null}

      {isReaderOpen && readerChapter !== null ? (
        <Reader.Root
          aria-labelledby="local-reader-title"
          chapterId={readerChapter.id}
          className="reader-preview"
          createPageImageSrc={createPageImageSrc}
          initialProgress={readerProgress}
          key={readerChapter.id}
          onProgressChange={handleProgressChange}
          pages={readerPages}
        >
          <Reader.Header className="reader-toolbar">
            <div>
              <Reader.Title id="local-reader-title">{t("reader.title")}</Reader.Title>
              <Reader.Counter>
                {({ current, total }) => t("reader.pageCounter", { current, total })}
              </Reader.Counter>
            </div>
            <Reader.Controls aria-label={t("reader.navigation")} className="reader-actions">
              <Reader.Previous className="secondary-action">{t("reader.previous")}</Reader.Previous>
              <Reader.Separator />
              <Reader.Next className="secondary-action">{t("reader.next")}</Reader.Next>
            </Reader.Controls>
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
        </Reader.Root>
      ) : null}
    </section>
  );
}
