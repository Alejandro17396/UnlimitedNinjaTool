import { t, type MessageKey } from "./i18n";

/** Issue codes that have a readable name and a stable explanation for the reader. The code itself
 * is never changed (filters, search and the data keep using it); it is only not the main text. */
const known: Record<string, { label: MessageKey; help: MessageKey }> = {
  EDITORIAL_NOTES_PENDING: {
    label: "gdIssueEditorialNotesPending",
    help: "gdIssueEditorialNotesPendingHelp",
  },
};
/** The name shown for an issue code (the code itself when it has none). */
export const issueLabel = (code: string): string =>
  known[code] ? t(known[code].label) : code;
/** The stable explanation of an issue code, when it has one. */
export const issueHelp = (code: string): string | null =>
  known[code] ? t(known[code].help) : null;
