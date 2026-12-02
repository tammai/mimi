// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setStoredUiLanguage } from "../../../lib/i18n";
import { useStore } from "../../../lib/store";
import { SettingsToastRegion } from "../feedback/SettingsToast";
import { LiveDubSettings } from "./LiveDubSettings";
import { liveDubCopy } from "./liveDubCopy";

const devices = vi.hoisted(() => vi.fn());
vi.mock("../../../lib/ipc", async original => ({
  ...(await original<typeof import("../../../lib/ipc")>()),
  liveDubOutputDevices: devices,
}));

const initial = useStore.getState();
const save = vi.fn();
let host: HTMLDivElement, root: Root;

beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  Element.prototype.scrollIntoView = vi.fn();
  setStoredUiLanguage("en");
  save.mockReset();
  save.mockResolvedValue(undefined);
  devices.mockReset();
  devices.mockResolvedValue([{ id: "virtual", name: "Virtual Cable" }]);
  useStore.setState({
    ...initial, initializationStatus: "ready", saveSettings: save,
    settings: {
      ...initial.settings, microphoneInputAvailable: true, audioInput: "both",
      liveDubAvailable: true, liveDubServiceSpeaks: true, liveDubEnabled: false, liveDubOutputDeviceId: "",
    },
    session: { ...initial.session, status: { kind: "idle" }, isActive: false, isPaused: false },
  }, true);
  host = document.createElement("div"); document.body.append(host); root = createRoot(host);
});

afterEach(async () => {
  await act(() => root.unmount()); host.remove();
  useStore.setState(initial, true); setStoredUiLanguage("system"); vi.unstubAllGlobals();
});

async function render() {
  await act(async () => root.render(<><LiveDubSettings /><SettingsToastRegion /></>));
}
const toggle = () => host.querySelector<HTMLButtonElement>(`[role="switch"][aria-label="${liveDubCopy().enabled}"]`)!;
const picker = () => host.querySelector<HTMLButtonElement>(`[role="combobox"][aria-label="${liveDubCopy().outputDevice}"]`)!;
const feedback = () => host.querySelector(".settings-row__feedback")?.textContent ?? null;

it("is hidden where no native player or microphone exists", async () => {
  useStore.setState({ settings: { ...useStore.getState().settings, liveDubAvailable: false } });
  await render();
  expect(host.querySelector("#live-dub")).toBeNull();
  expect(devices).not.toHaveBeenCalled();
});

it("saves the switch and a chosen device as preferences, never starting a session", async () => {
  await render();
  expect(devices).toHaveBeenCalledOnce();
  expect(picker().textContent).toContain(liveDubCopy().chooseDevice);
  expect(feedback()).toBeNull();
  await act(async () => toggle().click());
  expect(save).toHaveBeenCalledExactlyOnceWith({ liveDubEnabled: true });
  await act(async () => picker().click());
  const option = [...document.querySelectorAll('[role="option"]')].find(node => node.textContent === "Virtual Cable")!;
  await act(async () => (option as HTMLElement).click());
  expect(save).toHaveBeenLastCalledWith({ liveDubOutputDeviceId: "virtual" });
});

it("marks a saved device that is not connected", async () => {
  useStore.setState({ settings: { ...useStore.getState().settings, liveDubOutputDeviceId: "unplugged" } });
  await render();
  expect(picker().textContent).toContain(liveDubCopy().deviceMissing);
});

it.each([
  ["while a session is active", { session: { ...initial.session, status: { kind: "listening" as const }, isActive: true, isPaused: false } }, () => liveDubCopy().stopToChange, true],
  ["without the microphone", { settings: { audioInput: "system" as const } }, () => liveDubCopy().needsMicrophone, false],
  ["for a text-only service", { settings: { liveDubServiceSpeaks: false } }, () => liveDubCopy().textOnly, false],
])("explains why it cannot dub %s", async (_case, patch, message, locked) => {
  const state = useStore.getState();
  useStore.setState({
    ...("session" in patch ? { session: patch.session } : {}),
    settings: { ...state.settings, ...("settings" in patch ? patch.settings : {}) },
  });
  await render();
  expect(feedback()).toBe(message());
  expect(toggle().disabled).toBe(locked);
});

it("reports a rejected save in the shared toast", async () => {
  save.mockRejectedValue(new Error("live_dub_invalid_device"));
  await render();
  await act(async () => toggle().click());
  expect(document.body.textContent).toContain(liveDubCopy().saveFailed);
});

it("reports a failed device listing in the shared toast", async () => {
  devices.mockRejectedValue(new Error("unavailable"));
  await render();
  expect(document.body.textContent).toContain(liveDubCopy().devicesFailed);
});
