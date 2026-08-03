import { useTranslation } from "react-i18next";
import { LanguageSwitcher } from "./LanguageSwitcher";
import { LocalFolderImportPanel } from "./LocalFolderImportPanel";
import { ThemeSwitcher } from "./ThemeSwitcher";

export function AppShell() {
  const { t } = useTranslation();

  return (
    <div className="app-frame" data-slot="app-frame">
      <header className="app-toolbar" data-slot="app-toolbar">
        <div className="app-brand">
          <span aria-hidden="true" className="app-brand-mark">
            墨
          </span>
          <span>
            <strong>Inkline</strong>
            <small>{t("app.localReader")}</small>
          </span>
        </div>
        <div className="app-controls">
          <LanguageSwitcher />
          <ThemeSwitcher />
        </div>
      </header>

      <LocalFolderImportPanel />
    </div>
  );
}
