import {
  createContext,
  useCallback,
  useContext,
  useState,
  type ReactNode,
} from "react";

type ActivePopover = { id: string; pinned: boolean; scope: string };
interface Controller {
  active?: ActivePopover;
  show: (id: string) => void;
  pin: (id: string) => void;
  close: (id: string) => void;
  closeTemporary: (id: string) => void;
}
const Context = createContext<Controller | null>(null);

// One visible popover per catalogue detail. A pinned card takes priority over hover.
export function PopoverProvider({
  children,
  scope = "",
}: {
  children: ReactNode;
  scope?: string;
}) {
  const [active, setActive] = useState<ActivePopover>();
  const show = useCallback(
    (id: string) =>
      setActive((current) =>
        current?.scope === scope && current.pinned
          ? current
          : { id, pinned: false, scope },
      ),
    [scope],
  );
  const pin = useCallback(
    (id: string) => setActive({ id, pinned: true, scope }),
    [scope],
  );
  const close = useCallback(
    (id: string) =>
      setActive((current) =>
        current?.scope === scope && current.id === id ? undefined : current,
      ),
    [scope],
  );
  const closeTemporary = useCallback(
    (id: string) =>
      setActive((current) =>
        current?.scope === scope && current.id === id && !current.pinned
          ? undefined
          : current,
      ),
    [scope],
  );
  return (
    <Context.Provider
      value={{
        active: active?.scope === scope ? active : undefined,
        show,
        pin,
        close,
        closeTemporary,
      }}
    >
      {children}
    </Context.Provider>
  );
}
export function usePopoverController() {
  const controller = useContext(Context);
  if (!controller) throw new Error("DetailsPopover requires PopoverProvider");
  return controller;
}
