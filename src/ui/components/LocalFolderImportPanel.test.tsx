import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { MangaId } from "../../core/library";
import type { LibrarySnapshot } from "../../core/storage";
import "../../i18n";
import { LocalFolderImportPanel } from "./LocalFolderImportPanel";

const createdAt = "2026-06-13T12:00:00Z";
const createPageImageSrc = (path: string) => `asset://localhost/${encodeURIComponent(path)}`;
const source = {
  id: "source:local-folder:inkline",
  kind: "local-folder",
  name: "Inkline",
} as const;

const snapshot = {
  source,
  manga: {
    id: "manga:inkline",
    title: "Inkline",
    authors: [],
    status: "unknown",
    source,
    createdAt,
    updatedAt: createdAt,
  },
  chapters: [
    {
      id: "chapter:inkline:001",
      mangaId: "manga:inkline",
      title: "Inkline",
      index: 0,
      source,
      createdAt,
      updatedAt: createdAt,
    },
  ],
  pages: [
    {
      id: "page:inkline:0001",
      chapterId: "chapter:inkline:001",
      index: 0,
      resource: {
        kind: "file",
        path: "D:/library/Inkline/001.png",
      },
      displayName: "001",
    },
  ],
  libraryItem: {
    id: "library-item:inkline",
    mangaId: "manga:inkline",
    title: "Inkline",
    favorite: false,
    tags: [],
    rating: null,
    lastReadAt: null,
    createdAt,
    updatedAt: createdAt,
  },
} as const satisfies LibrarySnapshot;

describe("LocalFolderImportPanel", () => {
  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
  });

  it("imports a selected folder and reports the result", async () => {
    const selectFolder = vi
      .fn<() => Promise<string | null>>()
      .mockResolvedValue("D:/library/Inkline");
    const importLocalFolder = vi
      .fn<(path: string) => Promise<LibrarySnapshot>>()
      .mockResolvedValue(snapshot);

    render(
      <LocalFolderImportPanel
        createPageImageSrc={createPageImageSrc}
        getLibrarySnapshot={() => Promise.resolve(snapshot)}
        importLocalFolder={importLocalFolder}
        listLibraryItems={() => Promise.resolve([])}
        selectFolder={selectFolder}
      />,
    );

    await userEvent.click(screen.getByRole("button", { name: "Import Folder" }));

    await waitFor(() => expect(importLocalFolder).toHaveBeenCalledWith("D:/library/Inkline"));
    expect(screen.getByText("Imported Inkline with 1 page.")).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Inkline" })).toBeInTheDocument();
    expect(screen.getByText("001")).toBeInTheDocument();
  });

  it("imports a typed folder path without opening the folder picker", async () => {
    const selectFolder = vi.fn<() => Promise<string | null>>().mockResolvedValue(null);
    const importLocalFolder = vi
      .fn<(path: string) => Promise<LibrarySnapshot>>()
      .mockResolvedValue(snapshot);

    render(
      <LocalFolderImportPanel
        createPageImageSrc={createPageImageSrc}
        getLibrarySnapshot={() => Promise.resolve(snapshot)}
        importLocalFolder={importLocalFolder}
        listLibraryItems={() => Promise.resolve([])}
        selectFolder={selectFolder}
      />,
    );

    await userEvent.type(screen.getByLabelText("Folder path"), "D:\\Comics\\Example Book");
    await userEvent.click(screen.getByRole("button", { name: "Import Folder" }));

    expect(selectFolder).not.toHaveBeenCalled();
    await waitFor(() => expect(importLocalFolder).toHaveBeenCalledWith("D:\\Comics\\Example Book"));
  });

  it("loads persisted library items", async () => {
    render(
      <LocalFolderImportPanel
        createPageImageSrc={createPageImageSrc}
        getLibrarySnapshot={() => Promise.resolve(snapshot)}
        importLocalFolder={() => Promise.resolve(snapshot)}
        listLibraryItems={() => Promise.resolve([snapshot.libraryItem])}
        selectFolder={() => Promise.resolve(null)}
      />,
    );

    await waitFor(() => expect(screen.getByText("Inkline")).toBeInTheDocument());
    expect(screen.getByText("Updated 2026-06-13T12:00:00Z")).toBeInTheDocument();
  });

  it("opens a persisted library item snapshot", async () => {
    const getLibrarySnapshot = vi
      .fn<(mangaId: MangaId) => Promise<LibrarySnapshot | null>>()
      .mockResolvedValue(snapshot);

    render(
      <LocalFolderImportPanel
        createPageImageSrc={createPageImageSrc}
        getLibrarySnapshot={getLibrarySnapshot}
        importLocalFolder={() => Promise.resolve(snapshot)}
        listLibraryItems={() => Promise.resolve([snapshot.libraryItem])}
        selectFolder={() => Promise.resolve(null)}
      />,
    );

    await userEvent.click(await screen.findByRole("button", { name: "Open" }));

    expect(getLibrarySnapshot).toHaveBeenCalledWith("manga:inkline");
    expect(await screen.findByText("Chapters")).toBeInTheDocument();
    expect(screen.getByText("Pages")).toBeInTheDocument();
    expect(screen.getByText("001")).toBeInTheDocument();
  });

  it("does not import when folder selection is cancelled", async () => {
    const selectFolder = vi.fn<() => Promise<string | null>>().mockResolvedValue(null);
    const importLocalFolder = vi.fn<(path: string) => Promise<LibrarySnapshot>>();

    render(
      <LocalFolderImportPanel
        createPageImageSrc={createPageImageSrc}
        getLibrarySnapshot={() => Promise.resolve(snapshot)}
        importLocalFolder={importLocalFolder}
        listLibraryItems={() => Promise.resolve([])}
        selectFolder={selectFolder}
      />,
    );

    await userEvent.click(screen.getByRole("button", { name: "Import Folder" }));

    await waitFor(() => expect(selectFolder).toHaveBeenCalled());
    expect(importLocalFolder).not.toHaveBeenCalled();
  });
});
