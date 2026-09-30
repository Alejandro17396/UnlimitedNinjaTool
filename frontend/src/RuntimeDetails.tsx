import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { t } from "./i18n";
export function RuntimeDetails() {
  const [paths, setPaths] = useState<{
    database: string;
    asset_root: string;
    user_data?: string;
  }>();
  useEffect(() => {
    let active = true;
    void (async () => {
      try {
        const result = await invoke<{
          database: string;
          asset_root: string;
          user_data?: string;
        }>("get_runtime_paths");
        if (active) setPaths(result);
      } catch {
        /* Optional diagnostics must not interrupt catalogue navigation. */
      }
    })();
    return () => {
      active = false;
    };
  }, []);
  return paths ? (
    <dl className="fields">
      <dt>{t("databasePath")}</dt>
      <dd>
        <code>{paths.database}</code>
      </dd>
      <dt>{t("assetRoot")}</dt>
      <dd>
        <code>{paths.asset_root}</code>
      </dd>
      {paths.user_data && (
        <>
          <dt>{t("databasePathUser")}</dt>
          <dd>
            <code>{paths.user_data}</code>
          </dd>
        </>
      )}
    </dl>
  ) : null;
}
