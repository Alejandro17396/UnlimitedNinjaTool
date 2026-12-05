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
 * The active tab is the caller's when `active` is given (so a host can keep it across
 * navigation), and the component's own otherwise.
 */
export function Tabs({
  label,
  tabs,
  active: controlled,
  onActive,
  toolbar,
}: {
  label: string;
  tabs: TabDefinition[];
  toolbar?: ReactNode;
  active?: string;
  onActive?: (id: string) => void;
}) {
  const [own, setOwn] = useState(tabs[0]?.id);
  const active = controlled ?? own;
  const setActive = (id: string) => {
    setOwn(id);
    onActive?.(id);
  };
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
  const tablist = (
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
  );
  return (
    <div className="tabs">
      {toolbar ? (
        <div className="wb-tabbar">
          {tablist}
          {toolbar}
        </div>
      ) : (
        tablist
      )}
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
