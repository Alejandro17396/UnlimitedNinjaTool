import { useId, useState, type ReactNode } from "react";

/**
 * Section whose body can be collapsed by the user. Collapsing is presentation only: the
 * body stays mounted (hidden), so search text, filters, pages and edits are untouched.
 * The heading keeps a short summary visible in both states.
 */
export function CollapsibleSection({
  label,
  summary,
  className,
  defaultExpanded = true,
  children,
}: {
  label: string;
  summary?: ReactNode;
  className?: string;
  defaultExpanded?: boolean;
  children: ReactNode;
}) {
  const [expanded, setExpanded] = useState(defaultExpanded);
  const bodyId = useId();
  return (
    <section
      className={`collapsible ${className ?? ""}`.trim()}
      aria-label={label}
    >
      <h2 className="collapsible-heading">
        <button
          aria-expanded={expanded}
          aria-controls={bodyId}
          onClick={() => setExpanded(!expanded)}
        >
          <span aria-hidden="true" className="chevron">
            {expanded ? "▼" : "▶"}
          </span>
          {label}
          {summary !== undefined && (
            <span className="collapsible-summary"> · {summary}</span>
          )}
        </button>
      </h2>
      <div id={bodyId} hidden={!expanded}>
        {children}
      </div>
    </section>
  );
}
