import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { Library } from "./Library";

describe("Library compound layout", () => {
  afterEach(cleanup);

  it("exposes the B-layout slots without prescribing their content", () => {
    const { container } = render(
      <Library.Root>
        <Library.Rail>Navigation</Library.Rail>
        <Library.Main>
          <Library.Toolbar>Toolbar</Library.Toolbar>
          <Library.Grid>Grid</Library.Grid>
        </Library.Main>
        <Library.Inspector>Inspector</Library.Inspector>
      </Library.Root>,
    );

    expect(container.querySelector('[data-slot="library-root"]')).toBeInTheDocument();
    expect(container.querySelector('[data-slot="library-rail"]')).toBeInTheDocument();
    expect(container.querySelector('[data-slot="library-main"]')).toBeInTheDocument();
    expect(container.querySelector('[data-slot="library-toolbar"]')).toBeInTheDocument();
    expect(container.querySelector('[data-slot="library-grid"]')).toBeInTheDocument();
    expect(container.querySelector('[data-slot="library-inspector"]')).toBeInTheDocument();
  });
});
