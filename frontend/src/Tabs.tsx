import { useId, useState, type KeyboardEvent, type ReactNode } from "react";

export interface TabDefinition {
  id: string;
  label: string;
  badge?: number | string;
  content: ReactNode;
}

/**
 * Accessible tab set. Every panel stays mounted (inactive ones are hidden), so
 * table sorting/paging and open disclosures survive switching tabs and refreshed data.
 */
export function Tabs({
  label,
  tabs,
}: {
  label: string;
  tabs: TabDefinition[];
}) {
  const [active, setActive] = useState(tabs[0]?.id);
  const prefix = useId();
  const move = (event: KeyboardEvent, index: number) => {
    const step =
      event.key === "ArrowRight" ? 1 : event.key === "ArrowLeft" ? -1 : 0;
    const target =
      event.key === "Home"
        ? 0
        : event.key === "End"
          ? tabs.length - 1
          : step
            ? (index + step + tabs.length) % tabs.length
            : undefined;
    if (target === undefined) return;
    event.preventDefault();
    setActive(tabs[target].id);
    document.getElementById(`${prefix}-tab-${tabs[target].id}`)?.focus();
  };
  return (
    <div className="tabs">
      <div role="tablist" aria-label={label} className="tab-list">
        {tabs.map((tab, index) => (
          <button
            key={tab.id}
            id={`${prefix}-tab-${tab.id}`}
            role="tab"
            aria-selected={active === tab.id}
            aria-controls={`${prefix}-panel-${tab.id}`}
            tabIndex={active === tab.id ? 0 : -1}
            onClick={() => setActive(tab.id)}
            onKeyDown={(e) => move(e, index)}
          >
            {tab.label}
            {tab.badge !== undefined && (
              <span className="tab-badge"> {tab.badge}</span>
            )}
          </button>
        ))}
      </div>
      {tabs.map((tab) => (
        <div
          key={tab.id}
          id={`${prefix}-panel-${tab.id}`}
          role="tabpanel"
          aria-labelledby={`${prefix}-tab-${tab.id}`}
          className="tab-panel"
          hidden={active !== tab.id}
        >
          {tab.content}
        </div>
      ))}
    </div>
  );
}
