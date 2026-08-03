import { Button, ButtonGroup } from "@heroui/react";
import type { ComponentProps, KeyboardEvent, ReactNode } from "react";
import { createContext, useContext, useEffect, useMemo, useRef, useState } from "react";
import type { ChapterId, Page as LibraryPage, PageId } from "../../core/library";
import type { ReaderState, ReadingProgress } from "../../core/reader";
import {
  createReaderState,
  createReadingProgress,
  getCurrentPageId,
  goToNextPage,
  goToPreviousPage,
} from "../../core/reader";

type CreatePageImageSrc = (path: string) => string;

type ReaderContextValue = {
  close?: () => void;
  createPageImageSrc: CreatePageImageSrc;
  currentPage: LibraryPage | null;
  goNext: () => void;
  goPrevious: () => void;
  state: ReaderState;
};

const ReaderContext = createContext<ReaderContextValue | null>(null);

const useReaderContext = (): ReaderContextValue => {
  const value = useContext(ReaderContext);

  if (value === null) {
    throw new Error("Reader compound components must be used within Reader.Root.");
  }

  return value;
};

type ReaderRootProps = Omit<ComponentProps<"section">, "children" | "role"> & {
  chapterId: ChapterId;
  children: ReactNode;
  createPageImageSrc: CreatePageImageSrc;
  initialProgress?: ReadingProgress | null;
  now?: () => string;
  onClose?: () => void;
  onProgressChange?: (progress: ReadingProgress) => Promise<void> | void;
  pages: readonly LibraryPage[];
};

const getInitialPageIndex = (
  chapterId: ChapterId,
  pages: readonly LibraryPage[],
  progress: ReadingProgress | null | undefined,
): number => {
  if (progress?.chapterId !== chapterId) {
    return 0;
  }

  if (progress.pageId !== null) {
    const pageIndex = pages.findIndex((page) => page.id === progress.pageId);

    if (pageIndex >= 0) {
      return pageIndex;
    }
  }

  return progress.pageIndex;
};

function ReaderRoot({
  chapterId,
  children,
  createPageImageSrc,
  initialProgress,
  now = () => new Date().toISOString(),
  onClose,
  onKeyDown,
  onProgressChange,
  pages,
  tabIndex,
  ...props
}: ReaderRootProps) {
  const [state, setState] = useState<ReaderState>(() =>
    createReaderState({
      chapterId,
      currentPageIndex: getInitialPageIndex(chapterId, pages, initialProgress),
      pageIds: pages.map((page) => page.id),
    }),
  );
  const lastReportedPageIndex = useRef(state.currentPageIndex);
  const currentPageId = getCurrentPageId(state);
  const currentPage =
    currentPageId === null ? null : (pages.find((page) => page.id === currentPageId) ?? null);

  useEffect(() => {
    if (state.currentPageIndex === lastReportedPageIndex.current) {
      return;
    }

    lastReportedPageIndex.current = state.currentPageIndex;
    void onProgressChange?.(createReadingProgress(state, now()));
  }, [now, onProgressChange, state]);

  const value = useMemo<ReaderContextValue>(
    () => ({
      close: onClose,
      createPageImageSrc,
      currentPage,
      goNext: () => setState((current) => goToNextPage(current)),
      goPrevious: () => setState((current) => goToPreviousPage(current)),
      state,
    }),
    [createPageImageSrc, currentPage, onClose, state],
  );

  const handleKeyDown = (event: KeyboardEvent<HTMLElement>) => {
    onKeyDown?.(event);

    if (event.defaultPrevented || event.target !== event.currentTarget) {
      return;
    }

    const { direction } = state.preferences;
    const shouldGoNext =
      (direction === "right-to-left" && event.key === "ArrowLeft") ||
      (direction === "left-to-right" && event.key === "ArrowRight") ||
      (direction === "vertical" && event.key === "ArrowDown");
    const shouldGoPrevious =
      (direction === "right-to-left" && event.key === "ArrowRight") ||
      (direction === "left-to-right" && event.key === "ArrowLeft") ||
      (direction === "vertical" && event.key === "ArrowUp");

    if (shouldGoNext || shouldGoPrevious) {
      event.preventDefault();
      setState((current) => (shouldGoNext ? goToNextPage(current) : goToPreviousPage(current)));
    }
  };

  return (
    <ReaderContext.Provider value={value}>
      <section
        data-slot="reader"
        onKeyDown={handleKeyDown}
        role="region"
        tabIndex={tabIndex ?? 0}
        {...props}
      >
        {children}
      </section>
    </ReaderContext.Provider>
  );
}

function ReaderHeader(props: ComponentProps<"div">) {
  return <div data-slot="reader-header" {...props} />;
}

function ReaderTitle(props: ComponentProps<"h3">) {
  return <h3 data-slot="reader-title" {...props} />;
}

type ReaderCloseProps = Omit<ComponentProps<typeof Button>, "onPress">;

function ReaderClose({ variant = "tertiary", ...props }: ReaderCloseProps) {
  const { close } = useReaderContext();

  return (
    <Button
      data-slot="reader-close"
      isDisabled={close === undefined}
      onPress={close}
      variant={variant}
      {...props}
    />
  );
}

type ReaderCounterProps = Omit<ComponentProps<"p">, "children"> & {
  children: (value: { current: number; total: number }) => ReactNode;
};

function ReaderCounter({ children, ...props }: ReaderCounterProps) {
  const { state } = useReaderContext();

  return (
    <p data-slot="reader-counter" {...props}>
      {children({
        current: state.pageIds.length === 0 ? 0 : state.currentPageIndex + 1,
        total: state.pageIds.length,
      })}
    </p>
  );
}

function ReaderControls({
  size = "sm",
  variant = "secondary",
  ...props
}: ComponentProps<typeof ButtonGroup>) {
  return <ButtonGroup data-slot="reader-controls" size={size} variant={variant} {...props} />;
}

type ReaderNavigationButtonProps = Omit<ComponentProps<typeof Button>, "isDisabled" | "onPress">;

function ReaderPrevious(props: ReaderNavigationButtonProps) {
  const { goPrevious, state } = useReaderContext();

  return (
    <Button
      data-slot="reader-previous"
      isDisabled={state.currentPageIndex <= 0 || state.pageIds.length === 0}
      onPress={goPrevious}
      {...props}
    />
  );
}

function ReaderNext(props: ReaderNavigationButtonProps) {
  const { goNext, state } = useReaderContext();

  return (
    <Button
      data-slot="reader-next"
      isDisabled={state.pageIds.length === 0 || state.currentPageIndex >= state.pageIds.length - 1}
      onPress={goNext}
      {...props}
    />
  );
}

function ReaderViewport(props: ComponentProps<"div">) {
  return <div data-slot="reader-viewport" {...props} />;
}

function ReaderStatus(props: ComponentProps<"p">) {
  return <p data-slot="reader-status" {...props} />;
}

type ReaderPageProps = Omit<ComponentProps<"img">, "alt" | "src"> & {
  unsupportedMessage: ReactNode;
};

function ReaderPage({ onError, unsupportedMessage, ...props }: ReaderPageProps) {
  const { createPageImageSrc, currentPage } = useReaderContext();
  const [failedPageId, setFailedPageId] = useState<PageId | null>(null);
  const pagePath = currentPage?.resource.kind === "file" ? currentPage.resource.path : null;
  const imageSrc = useMemo(
    () => (pagePath === null ? null : createPageImageSrc(pagePath)),
    [createPageImageSrc, pagePath],
  );

  if (currentPage === null || imageSrc === null || failedPageId === currentPage.id) {
    return <p data-slot="reader-fallback">{unsupportedMessage}</p>;
  }

  return (
    <img
      alt={currentPage.displayName}
      data-slot="reader-page"
      draggable={false}
      onError={(event) => {
        setFailedPageId(currentPage.id);
        onError?.(event);
      }}
      src={imageSrc}
      {...props}
    />
  );
}

export const Reader = {
  Close: ReaderClose,
  Controls: ReaderControls,
  Counter: ReaderCounter,
  Header: ReaderHeader,
  Next: ReaderNext,
  Page: ReaderPage,
  Previous: ReaderPrevious,
  Root: ReaderRoot,
  Separator: ButtonGroup.Separator,
  Status: ReaderStatus,
  Title: ReaderTitle,
  Viewport: ReaderViewport,
} as const;
