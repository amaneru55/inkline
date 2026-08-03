import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import "../../i18n";
import { AppShell } from "./AppShell";

vi.mock("./LanguageSwitcher", () => ({
  LanguageSwitcher: () => <button type="button">Language</button>,
}));

vi.mock("./ThemeSwitcher", () => ({
  ThemeSwitcher: () => <button type="button">Appearance</button>,
}));

vi.mock("./LocalFolderImportPanel", () => ({
  LocalFolderImportPanel: () => <section data-slot="library-workspace">Library workspace</section>,
}));

describe("AppShell", () => {
  afterEach(() => {
    cleanup();
  });

  it("renders a compact desktop frame without landing-page marketing", () => {
    const { container } = render(<AppShell />);

    expect(container.querySelector('[data-slot="app-frame"]')).toBeInTheDocument();
    expect(container.querySelector('[data-slot="app-toolbar"]')).toBeInTheDocument();
    expect(container.querySelector('[data-slot="library-workspace"]')).toBeInTheDocument();
    expect(screen.queryByText("Planned capabilities")).not.toBeInTheDocument();
    expect(screen.queryByText("Inkline Comic Reader")).not.toBeInTheDocument();
  });
});
