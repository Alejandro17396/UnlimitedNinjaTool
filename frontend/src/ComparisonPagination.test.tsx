import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { ComparisonPagination } from "./ComparisonPagination";
import { setLocale } from "./i18n";

it("clamps a shrinking collection, resets filters and never resurrects an invalid old page", async () => {
  setLocale("en");
  const user = userEvent.setup();
  const items = Array.from({ length: 21 }, (_, i) => i);
  const view = (values: number[], reset = "all") => (
    <ComparisonPagination items={values} reset={reset} label="Changes">
      {(page) => (
        <ul>
          {page.map((i) => (
            <li key={i}>Item {i}</li>
          ))}
        </ul>
      )}
    </ComparisonPagination>
  );
  const rendered = render(view(items));
  await user.click(screen.getByRole("button", { name: "Next" }));
  await user.click(screen.getByRole("button", { name: "Next" }));
  expect(screen.getByText("Page 3 of 3")).toBeVisible();
  rendered.rerender(view(items.slice(0, 9)));
  expect(screen.getByText("Page 2 of 2")).toBeVisible();
  expect(screen.getAllByRole("listitem")).toHaveLength(1);
  rendered.rerender(view(items));
  expect(screen.getByText("Page 2 of 3")).toBeVisible();
  rendered.rerender(view(items, "only differences"));
  expect(screen.getByText("Page 1 of 3")).toBeVisible();
  rendered.rerender(view([], "only differences"));
  expect(screen.queryByRole("navigation")).toBeNull();
  expect(screen.queryAllByRole("listitem")).toHaveLength(0);
  rendered.rerender(view(items, "only differences"));
  expect(screen.getByText("Page 1 of 3")).toBeVisible();
});
