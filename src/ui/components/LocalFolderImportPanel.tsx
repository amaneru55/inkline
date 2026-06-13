import { Button } from "@heroui/react";
import { open } from "@tauri-apps/plugin-dialog";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { LibrarySnapshot, LibraryStorageStore } from "../../core/storage";
import { createTauriLibraryStorageStore } from "../../infrastructure/storage/tauriLibraryStorageStore";

type ImportStatus = "idle" | "selecting" | "importing" | "success" | "error";

type SelectFolder = () => Promise<string | null>;
type ImportLocalFolder = (path: string) => Promise<LibrarySnapshot>;

type LocalFolderImportPanelProps = {
  importLocalFolder?: ImportLocalFolder;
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

export function LocalFolderImportPanel({
  importLocalFolder = createImportLocalFolder(createTauriLibraryStorageStore()),
  selectFolder = defaultSelectFolder,
}: LocalFolderImportPanelProps) {
  const { t } = useTranslation();
  const [status, setStatus] = useState<ImportStatus>("idle");
  const [snapshot, setSnapshot] = useState<LibrarySnapshot | null>(null);
  const [error, setError] = useState<string | null>(null);

  const isBusy = status === "selecting" || status === "importing";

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
    </section>
  );
}
