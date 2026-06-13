import { Button } from "@heroui/react";
import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import type { LibraryItem } from "../../core/library";
import type { LibrarySnapshot, LibraryStorageStore } from "../../core/storage";
import { createTauriLibraryStorageStore } from "../../infrastructure/storage/tauriLibraryStorageStore";

type ImportStatus = "idle" | "selecting" | "importing" | "success" | "error";

type SelectFolder = () => Promise<string | null>;
type ImportLocalFolder = (path: string) => Promise<LibrarySnapshot>;
type ListLibraryItems = () => Promise<readonly LibraryItem[]>;

type LocalFolderImportPanelProps = {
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

const defaultStore = createTauriLibraryStorageStore();

export function LocalFolderImportPanel({
  importLocalFolder = createImportLocalFolder(defaultStore),
  listLibraryItems = createListLibraryItems(defaultStore),
  selectFolder = defaultSelectFolder,
}: LocalFolderImportPanelProps) {
  const { t } = useTranslation();
  const [status, setStatus] = useState<ImportStatus>("idle");
  const [snapshot, setSnapshot] = useState<LibrarySnapshot | null>(null);
  const [items, setItems] = useState<readonly LibraryItem[]>([]);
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
      const selectedPath = await selectFolder();

      if (selectedPath === null) {
        setStatus("idle");
        return;
      }

      setStatus("importing");
      const importedSnapshot = await importLocalFolder(selectedPath);

      setSnapshot(importedSnapshot);
      setItems(await listLibraryItems());
      setStatus("success");
    } catch (cause) {
      setStatus("error");
      setError(cause instanceof Error ? cause.message : t("import.errorFallback"));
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
              <li key={item.id}>
                <strong>{item.title}</strong>
                <span>{t("library.itemMeta", { updatedAt: item.updatedAt })}</span>
              </li>
            ))}
          </ul>
        ) : (
          <p>{t("library.empty")}</p>
        )}
      </section>
    </section>
  );
}
