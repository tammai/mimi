import { useCallback, useEffect, useRef, useState } from "react";
import { Select } from "../../../components/inputs/Select";
import { Switch } from "../../../components/inputs/Switch";
import { liveDubOutputDevices } from "../../../lib/ipc";
import { useStore } from "../../../lib/store";
import type { LiveDubOutputDevice, SettingsDraft } from "../../../lib/types";
import { SettingsRow, SettingsSection } from "../controls/SettingsPrimitives";
import { useSettingsToast } from "../feedback/useSettingsToast";
import { liveDubCopy } from "./liveDubCopy";

/**
 * Live Dub plays the microphone's spoken translation on a chosen output
 * device. Like the other listening settings it changes only while stopped;
 * the native side applies it when the next session starts.
 */
export function LiveDubSettings() {
  const available = useStore(state =>
    state.settings.liveDubAvailable === true && state.settings.microphoneInputAvailable === true);
  const enabled = useStore(state => state.settings.liveDubEnabled === true);
  const deviceId = useStore(state => state.settings.liveDubOutputDeviceId ?? "");
  const serviceSpeaks = useStore(state => state.settings.liveDubServiceSpeaks === true);
  const microphoneSelected = useStore(state => (state.settings.audioInput ?? "system") !== "system");
  const sessionActive = useStore(state => state.session.isActive);
  const ready = useStore(state => state.initializationStatus === "ready");
  const saveSettings = useStore(state => state.saveSettings);
  const [devices, setDevices] = useState<LiveDubOutputDevice[] | null>(null);
  const [saving, setSaving] = useState(false);
  const { beginToast } = useSettingsToast();
  const latestRequest = useRef(0);
  const copy = liveDubCopy();

  // Devices come and go (a virtual driver can be installed while settings is
  // open), so the list refreshes on mount and every time the picker opens.
  const loadDevices = useCallback(() => {
    const request = ++latestRequest.current;
    liveDubOutputDevices().then(
      list => { if (request === latestRequest.current) setDevices(list); },
      () => {
        if (request !== latestRequest.current) return;
        setDevices([]);
        beginToast()(liveDubCopy().devicesFailed, true);
      },
    );
  }, [beginToast]);
  useEffect(() => {
    if (available) loadDevices();
  }, [available, loadDevices]);

  if (!available) return null;

  const locked = !ready || sessionActive || saving;
  const save = async (draft: SettingsDraft) => {
    const notify = beginToast();
    setSaving(true);
    try { await saveSettings(draft); }
    catch { notify(liveDubCopy().saveFailed, true); }
    finally { setSaving(false); }
  };
  const savedDeviceConnected = devices?.some(device => device.id === deviceId) ?? true;
  const feedback = sessionActive ? copy.stopToChange
    : !microphoneSelected ? copy.needsMicrophone
      : !serviceSpeaks ? copy.textOnly
        : undefined;

  return <SettingsSection id="live-dub" title={copy.title}>
    <SettingsRow label={copy.enabled} description={copy.help}
      feedback={feedback}>
      <Switch aria-label={copy.enabled} checked={enabled} disabled={locked}
        onChange={checked => void save({ liveDubEnabled: checked })} />
    </SettingsRow>
    <SettingsRow label={copy.outputDevice}>
      <span className="settings-select-wrap">
        <Select label={copy.outputDevice} value={deviceId} disabled={locked && !saving} busy={saving}
          options={(devices ?? []).map(device => ({ value: device.id, label: device.name }))}
          valueLabel={deviceId === "" ? copy.chooseDevice : savedDeviceConnected ? undefined : copy.deviceMissing}
          onOpen={loadDevices}
          onChange={id => { if (id !== deviceId) void save({ liveDubOutputDeviceId: id }); }} />
      </span>
    </SettingsRow>
  </SettingsSection>;
}
