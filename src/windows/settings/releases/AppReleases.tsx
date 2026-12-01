import { useEffect, useState } from "react";
import { I18N } from "../../../lib/i18n";
import { appOpenReleases, isTauri } from "../../../lib/ipc";
import { SettingsRow } from "../controls/SettingsPrimitives";
import { useSettingsToast } from "../feedback/useSettingsToast";

/** Shows the running version and opens the fixed releases page on request.
 * This fork has no in-app updater: nothing here checks for, downloads or
 * installs updates; new versions are installed manually from that page. */
export function AppReleases() {
  const [currentVersion, setCurrentVersion] = useState<string>();
  const [opening, setOpening] = useState(false);
  const { beginToast } = useSettingsToast();

  useEffect(() => {
    if (!isTauri) return;
    let mounted = true;
    void import("@tauri-apps/api/app")
      .then(({ getVersion }) => getVersion())
      .then(version => { if (mounted) setCurrentVersion(version); })
      // The version label is informational; the releases link still works.
      .catch(() => undefined);
    return () => { mounted = false; };
  }, []);

  const openReleases = async () => {
    if (opening) return;
    setOpening(true);
    const notify = beginToast();
    try { await appOpenReleases(); }
    catch { notify(I18N.settings.openUpdateFailed, true); }
    finally { setOpening(false); }
  };

  return (
    <SettingsRow label={I18N.settings.softwareUpdate}>
      {currentVersion && <span className="app-releases__version">
        <span className="settings-sr-only">{I18N.settings.currentVersion(currentVersion)}</span>
        <span aria-hidden="true">v{currentVersion}</span>
      </span>}
      <button type="button" className="settings-button settings-button--quiet"
        disabled={opening} aria-busy={opening} onClick={() => void openReleases()}>
        {opening ? I18N.settings.openingUpdateRecovery : I18N.settings.openReleaseRecovery}
      </button>
    </SettingsRow>
  );
}
