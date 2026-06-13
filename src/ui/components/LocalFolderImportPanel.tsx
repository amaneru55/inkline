import { Button, Input, Label, TextField } from "@heroui/react";
import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import type { LibraryItem, MangaId } from "../../core/library";
import type { LibrarySnapshot, LibraryStorageStore } from "../../core/storage";
import { createTauriLibraryStorageStore } from "../../infrastructure/storage/tauriLibraryStorageStore";

type ImportStatus = "idle" | "selecting" | "importing" | "success" | "error";

type SelectFolder = () => Promise<string | null>;
type ImportLocalFolder = (path: string) => Promise<LibrarySnapshot>;
type ListLibraryItems = () => Promise<readonly LibraryItem[]>;
type GetLibrarySnapshot = (mangaId: MangaId) => Promise<LibrarySnapshot | null>;

type LocalFolderImportPanelProps = {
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

export function LocalFolderImportPanel({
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

  const isBusy = status === "selecting" || status === "importing";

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
      setSnapshot(await getLibrarySnapshot(item.mangaId));
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : t("library.detailError"));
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
        </section>
      ) : null}
    </section>
  );
}
