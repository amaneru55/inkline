import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { ChapterId, Page, PageId } from "../../core/library";
import type { ReadingProgress } from "../../core/reader";
import { Reader } from "./Reader";

const chapterId = "chapter:inkline:001" as ChapterId;

const pages = ["001", "002", "003"].map(
  (displayName, index): Page => ({
    id: `page:inkline:${displayName}` as PageId,
    chapterId,
    index,
    resource: {
      kind: "file",
      path: `D:/library/Inkline/${displayName}.png`,
    },
    displayName,
  }),
);

const savedProgress: ReadingProgress = {
  chapterId,
  pageId: pages[1]?.id ?? null,
  pageIndex: 1,
  pageCount: pages.length,
  completed: false,
  updatedAt: "2026-08-03T12:00:00Z",
};

const renderReader = ({
  initialProgress = savedProgress,
  onClose = vi.fn(),
  onProgressChange = vi.fn(),
  readerPages = pages,
}: {
  initialProgress?: ReadingProgress | null;
  onClose?: () => void;
  onProgressChange?: (progress: ReadingProgress) => void;
  readerPages?: readonly Page[];
} = {}) => {
  const result = render(
    <Reader.Root
      aria-labelledby="reader-title"
      chapterId={chapterId}
      createPageImageSrc={(path) => `asset://localhost/${encodeURIComponent(path)}`}
      initialProgress={initialProgress}
      now={() => "2026-08-03T13:00:00Z"}
      onClose={onClose}
      onProgressChange={onProgressChange}
      pages={readerPages}
    >
      <Reader.Header>
        <div>
          <Reader.Close>Back to library</Reader.Close>
          <Reader.Title id="reader-title">Reader</Reader.Title>
          <Reader.Counter>{({ current, total }) => `Page ${current} / ${total}`}</Reader.Counter>
        </div>
        <Reader.Controls aria-label="Page navigation">
          <Reader.Previous>Previous</Reader.Previous>
          <Reader.Next>
            <Reader.Separator />
            Next
          </Reader.Next>
        </Reader.Controls>
      </Reader.Header>
      <Reader.Viewport>
        <Reader.Page unsupportedMessage="Unsupported page resource." />
      </Reader.Viewport>
    </Reader.Root>,
  );

  return { ...result, onClose, onProgressChange };
};

describe("Reader compound component", () => {
  afterEach(() => {
    cleanup();
  });

  it("restores progress and exposes the expected slots", () => {
    const { container } = renderReader();

    expect(screen.getByRole("region", { name: "Reader" })).toHaveAttribute("data-slot", "reader");
    expect(container.querySelector('[data-slot="reader-header"]')).toBeInTheDocument();
    expect(container.querySelector('[data-slot="reader-controls"]')).toBeInTheDocument();
    expect(container.querySelector('[data-slot="reader-viewport"]')).toBeInTheDocument();
    expect(container.querySelector('[data-slot="reader-page"]')).toBeInTheDocument();
    const separator = container.querySelector<HTMLElement>('[data-slot="button-group-separator"]');
    expect(separator).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Next" })).toContainElement(separator);
    expect(screen.getByText("Page 2 / 3")).toBeInTheDocument();
    expect(screen.getByRole("img", { name: "002" })).toHaveAttribute(
      "src",
      "asset://localhost/D%3A%2Flibrary%2FInkline%2F002.png",
    );
  });

  it("exits through the close compound slot", async () => {
    const onClose = vi.fn();
    renderReader({ onClose });

    await userEvent.click(screen.getByRole("button", { name: "Back to library" }));

    expect(onClose).toHaveBeenCalledOnce();
  });

  it("navigates with shared reader state and reports durable progress", async () => {
    const onProgressChange = vi.fn<(progress: ReadingProgress) => void>();
    renderReader({ onProgressChange });

    await userEvent.click(screen.getByRole("button", { name: "Next" }));

    expect(screen.getByText("Page 3 / 3")).toBeInTheDocument();
    expect(screen.getByRole("img", { name: "003" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Next" })).toBeDisabled();
    expect(onProgressChange).toHaveBeenLastCalledWith({
      chapterId,
      pageId: pages[2]?.id,
      pageIndex: 2,
      pageCount: 3,
      completed: true,
      updatedAt: "2026-08-03T13:00:00Z",
    });

    await userEvent.click(screen.getByRole("button", { name: "Previous" }));

    expect(screen.getByText("Page 2 / 3")).toBeInTheDocument();
    expect(onProgressChange).toHaveBeenLastCalledWith({
      chapterId,
      pageId: pages[1]?.id,
      pageIndex: 1,
      pageCount: 3,
      completed: false,
      updatedAt: "2026-08-03T13:00:00Z",
    });
  });

  it("supports reader keyboard navigation without hijacking focused controls", async () => {
    renderReader({ initialProgress: null });
    const reader = screen.getByRole("region", { name: "Reader" });

    reader.focus();
    await userEvent.keyboard("{ArrowLeft}");

    expect(screen.getByText("Page 2 / 3")).toBeInTheDocument();

    screen.getByRole("button", { name: "Previous" }).focus();
    await userEvent.keyboard("{ArrowLeft}");

    expect(screen.getByText("Page 2 / 3")).toBeInTheDocument();
  });

  it("shows a fallback for page resources the local reader cannot render", () => {
    const remotePage: Page = {
      ...pages[0],
      resource: {
        kind: "remote",
        url: "https://example.com/page.png",
      },
    };

    renderReader({ initialProgress: null, readerPages: [remotePage] });

    expect(screen.queryByRole("img")).not.toBeInTheDocument();
    expect(screen.getByText("Unsupported page resource.")).toHaveAttribute(
      "data-slot",
      "reader-fallback",
    );
  });
});
