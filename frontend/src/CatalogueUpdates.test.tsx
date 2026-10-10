import { render, screen, within, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, afterEach, expect, it, vi } from "vitest";
import { CatalogueUpdates } from "./CatalogueUpdates";
import {
  catalogueExchangeApi as api,
  type PackagePreview,
} from "./catalogueExchangeApi";
import { setLocale } from "./i18n";

vi.mock("./catalogueExchangeApi", () => ({
  catalogueExchangeApi: {
    export: vi.fn(),
    preview: vi.fn(),
    apply: vi.fn(),
    discard: vi.fn(),
    guide: vi.fn(),
  },
}));
const preview: PackagePreview = {
  token: "verified",
  file_name: "October.uncatalogue",
  base_revision: 4,
  added: [{ area: "content", id: "ninja:custom:new", name: "New Ninja" }],
  updated: [],
  conflicts: [{ area: "content", id: "ninja:natsu", name: "Natsu" }],
  unchanged: 100,
  has_changes: true,
};
beforeEach(() => {
  vi.clearAllMocks();
  setLocale("en");
  vi.mocked(api.discard).mockResolvedValue();
  vi.mocked(api.preview).mockResolvedValue(preview);
});
afterEach(() => setLocale("en"));

it("exports to the native save dialog and guides without enabling editing", async () => {
  vi.mocked(api.export).mockResolvedValue({
    path: "D:/catalogue.uncatalogue",
    definitions: 196,
    images: 1075,
  });
  vi.mocked(api.guide).mockResolvedValue("D:/UnlimitedNinja-AI-Guide");
  const user = userEvent.setup();
  render(<CatalogueUpdates editing={false} onWritten={vi.fn()} />);
  await user.click(screen.getByRole("button", { name: "Export catalogue…" }));
  expect(
    await screen.findByText("D:/catalogue.uncatalogue"),
  ).toBeInTheDocument();
  expect(screen.getByText("196 definitions · 1075 images")).toBeInTheDocument();
  await user.click(screen.getByRole("button", { name: "Save AI guide…" }));
  expect(
    await screen.findByText("D:/UnlimitedNinja-AI-Guide"),
  ).toBeInTheDocument();
  expect(api.apply).not.toHaveBeenCalled();
});

it("compares without writing, preserves conflicts and requires editing and confirmation", async () => {
  const user = userEvent.setup();
  const onWritten = vi.fn();
  const view = render(
    <CatalogueUpdates editing={false} onWritten={onWritten} />,
  );
  await user.click(screen.getByRole("button", { name: "Import update…" }));
  expect(await screen.findByText("October.uncatalogue")).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Apply update" })).toBeDisabled();
  expect(api.apply).not.toHaveBeenCalled();
  view.rerender(<CatalogueUpdates editing onWritten={onWritten} />);
  await user.click(screen.getByRole("button", { name: "Apply update" }));
  const confirmation = screen.getByRole("alertdialog");
  expect(api.apply).not.toHaveBeenCalled();
  vi.mocked(api.apply).mockResolvedValue({
    operation: "IMPORT_PACKAGE",
    content_id: null,
    content_name: preview.file_name,
    previous_revision: 4,
    revision: 5,
    identity: "test@1+r5",
    backup: "before.sqlite",
    installed_images: 2,
    warnings: 1,
  });
  await user.click(
    within(confirmation).getByRole("button", { name: "Apply update" }),
  );
  await waitFor(() => expect(onWritten).toHaveBeenCalledOnce());
  expect(api.apply).toHaveBeenCalledWith(preview);
  expect(screen.queryByText("October.uncatalogue")).not.toBeInTheDocument();
});

it("disables repeat applications and distinguishes conflicts from an already applied package", async () => {
  vi.mocked(api.preview).mockResolvedValue({
    ...preview,
    added: [],
    conflicts: [],
    has_changes: false,
  });
  const user = userEvent.setup();
  render(<CatalogueUpdates editing onWritten={vi.fn()} />);
  await user.click(screen.getByRole("button", { name: "Import update…" }));
  expect(
    await screen.findByText("This package's changes are already applied."),
  ).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Apply update" })).toBeDisabled();
  vi.mocked(api.preview).mockResolvedValue({
    ...preview,
    added: [],
    has_changes: false,
  });
  await user.click(screen.getByRole("button", { name: "Import update…" }));
  expect(
    await screen.findByText("This package has no compatible pending changes."),
  ).toBeInTheDocument();
});

it("clears a stale or corrupt comparison and never retries a write silently", async () => {
  const user = userEvent.setup();
  render(<CatalogueUpdates editing onWritten={vi.fn()} />);
  await user.click(screen.getByRole("button", { name: "Import update…" }));
  await screen.findByText("October.uncatalogue");
  vi.mocked(api.preview).mockRejectedValue({
    code: "INVALID_DATA",
    message: "Checksum mismatch",
  });
  await user.click(screen.getByRole("button", { name: "Import update…" }));
  expect(await screen.findByRole("alert")).toHaveTextContent(
    "Checksum mismatch",
  );
  expect(
    screen.queryByRole("button", { name: "Apply update" }),
  ).not.toBeInTheDocument();
  expect(api.apply).not.toHaveBeenCalled();
});

it("keeps the comparison when a picker is cancelled and shows Spanish actions", async () => {
  setLocale("es");
  const user = userEvent.setup();
  render(<CatalogueUpdates editing onWritten={vi.fn()} />);
  await user.click(
    screen.getByRole("button", { name: "Importar actualización…" }),
  );
  await screen.findByText("October.uncatalogue");
  vi.mocked(api.preview).mockResolvedValue(null);
  await user.click(
    screen.getByRole("button", { name: "Importar actualización…" }),
  );
  expect(screen.getByText("October.uncatalogue")).toBeInTheDocument();
  expect(
    screen.getByRole("button", { name: "Guardar guía para IA…" }),
  ).toBeEnabled();
});
