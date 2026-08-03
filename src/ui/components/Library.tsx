import type { ComponentProps } from "react";

const joinClassNames = (slotClass: string, className?: string): string =>
  className === undefined ? slotClass : `${slotClass} ${className}`;

function LibraryRoot({ className, ...props }: ComponentProps<"section">) {
  return (
    <section
      {...props}
      className={joinClassNames("library-root", className)}
      data-slot="library-root"
    />
  );
}

function LibraryRail({ className, ...props }: ComponentProps<"nav">) {
  return (
    <nav
      {...props}
      className={joinClassNames("library-rail", className)}
      data-slot="library-rail"
    />
  );
}

function LibraryMain({ className, ...props }: ComponentProps<"section">) {
  return (
    <section
      {...props}
      className={joinClassNames("library-main", className)}
      data-slot="library-main"
    />
  );
}

function LibraryToolbar({ className, ...props }: ComponentProps<"header">) {
  return (
    <header
      {...props}
      className={joinClassNames("library-toolbar", className)}
      data-slot="library-toolbar"
    />
  );
}

function LibraryGrid({ className, ...props }: ComponentProps<"div">) {
  return (
    <div
      {...props}
      className={joinClassNames("library-grid", className)}
      data-slot="library-grid"
    />
  );
}

function LibraryInspector({ className, ...props }: ComponentProps<"aside">) {
  return (
    <aside
      {...props}
      className={joinClassNames("library-inspector", className)}
      data-slot="library-inspector"
    />
  );
}

export const Library = {
  Grid: LibraryGrid,
  Inspector: LibraryInspector,
  Main: LibraryMain,
  Rail: LibraryRail,
  Root: LibraryRoot,
  Toolbar: LibraryToolbar,
};
