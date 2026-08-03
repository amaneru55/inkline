import { Button, Input, Label, TextField } from "@heroui/react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import type { LibraryItem, MangaId, Page } from "../../core/library";
import type { LibrarySnapshot, LibraryStorageStore } from "../../core/storage";
import { createTauriLibraryStorageStore } from "../../infrastructure/storage/tauriLibraryStorageStore";

type ImportStatus = "idle" | "selecting" | "importing" | "success" | "error";

type SelectFolder = () => Promise<string | null>;
type ImportLocalFolder = (path: string) => Promise<LibrarySnapshot>;
type ListLibraryItems = () => Promise<readonly LibraryItem[]>;
type GetLibrarySnapshot = (mangaId: MangaId) => Promise<LibrarySnapshot | null>;
type CreatePageImageSrc = (path: string) => string;

type LocalFolderImportPanelProps = {
  createPageImageSrc?: CreatePageImageSrc;
  getLibrarySnapshot?: GetLibrarySnapshot;
  importLocalFolder?: ImportLocalFolder;
  listLibraryItems?: ListLibraryItems;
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

const defaultStore = createTauriLibraryStorageStore();
const defaultImportLocalFolder = createImportLocalFolder(defaultStore);
const defaultListLibraryItems = createListLibraryItems(defaultStore);
const defaultGetLibrarySnapshot = createGetLibrarySnapshot(defaultStore);

const getLocalPagePath = (page: Page): string | null =>
  page.resource.kind === "file" ? page.resource.path : null;

export function LocalFolderImportPanel({
  createPageImageSrc = convertFileSrc,
  getLibrarySnapshot = defaultGetLibrarySnapshot,
  importLocalFolder = defaultImportLocalFolder,
  listLibraryItems = defaultListLibraryItems,
  selectFolder = defaultSelectFolder,
}: LocalFolderImportPanelProps) {
  const { t } = useTranslation();
  const [status, setStatus] = useState<ImportStatus>("idle");
  const [snapshot, setSnapshot] = useState<LibrarySnapshot | null>(null);
  const [selectedMangaId, setSelectedMangaId] = useState<MangaId | null>(null);
  const [items, setItems] = useState<readonly LibraryItem[]>([]);
  const [manualPath, setManualPath] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [readerPageIndex, setReaderPageIndex] = useState<number | null>(null);
  const [readerError, setReaderError] = useState<string | null>(null);

  const isBusy = status === "selecting" || status === "importing";
  const readerPage =
    snapshot !== null && readerPageIndex !== null
      ? (snapshot.pages[readerPageIndex] ?? null)
      : null;
  const readerPagePath = readerPage === null ? null : getLocalPagePath(readerPage);
  const readerImageSrc = useMemo(
    () => (readerPagePath === null ? null : createPageImageSrc(readerPagePath)),
    [createPageImageSrc, readerPagePath],
  );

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
      setReaderPageIndex(importedSnapshot.pages.length > 0 ? 0 : null);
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

    try {
      const loadedSnapshot = await getLibrarySnapshot(item.mangaId);
      setSnapshot(loadedSnapshot);
      setReaderPageIndex(loadedSnapshot !== null && loadedSnapshot.pages.length > 0 ? 0 : null);
      setReaderError(null);
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : t("library.detailError"));
    }
  };

  const handleOpenReader = () => {
    if (snapshot === null || snapshot.pages.length === 0) {
      setReaderError(t("reader.empty"));
      return;
    }

    setReaderPageIndex(0);
    setReaderError(null);
  };

  const handlePreviousPage = () => {
    setReaderError(null);
    setReaderPageIndex((current) => (current === null ? 0 : Math.max(0, current - 1)));
  };

  const handleNextPage = () => {
    if (snapshot === null) {
      return;
    }

    setReaderError(null);
    setReaderPageIndex((current) =>
      current === null ? 0 : Math.min(snapshot.pages.length - 1, current + 1),
    );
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
            onPress={handleOpenReader}
          >
            {t("reader.open")}
          </Button>
        </section>
      ) : null}

      {readerPageIndex !== null && snapshot !== null ? (
        <section className="reader-preview" aria-labelledby="local-reader-title">
          <div className="reader-toolbar">
            <div>
              <h3 id="local-reader-title">{t("reader.title")}</h3>
              <p>
                {t("reader.pageCounter", {
                  current: readerPageIndex + 1,
                  total: snapshot.pages.length,
                })}
              </p>
            </div>
            <div className="reader-actions">
              <Button
                className="secondary-action"
                isDisabled={readerPageIndex === 0}
                onPress={handlePreviousPage}
                size="sm"
              >
                {t("reader.previous")}
              </Button>
              <Button
                className="secondary-action"
                isDisabled={readerPageIndex >= snapshot.pages.length - 1}
                onPress={handleNextPage}
                size="sm"
              >
                {t("reader.next")}
              </Button>
            </div>
          </div>
          {readerImageSrc !== null && readerPage !== null ? (
            <img
              alt={readerPage.displayName}
              className="reader-image"
              draggable={false}
              src={readerImageSrc}
            />
          ) : (
            <p className="reader-error">{readerError ?? t("reader.unsupportedResource")}</p>
          )}
        </section>
      ) : null}
    </section>
  );
}
