// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { I18N } from "../../../lib/i18n";
import { appOpenReleases } from "../../../lib/ipc";
import { AppReleases } from "./AppReleases";
import { SettingsToastRegion } from "../feedback/SettingsToast";

vi.mock("../../../lib/ipc", () => ({ isTauri: false, appOpenReleases: vi.fn(), setOverlayPointerCursor: vi.fn() }));
let host: HTMLDivElement, root: Root;
beforeEach(() => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.mocked(appOpenReleases).mockReset();
  host = document.createElement("div"); document.body.append(host); root = createRoot(host);
});
afterEach(async () => { await act(async () => root.unmount()); host.remove(); vi.unstubAllGlobals(); });
async function render() { await act(async () => root.render(<><AppReleases /><SettingsToastRegion /></>)); }
async function openReleases() {
  await act(async () => [...host.querySelectorAll<HTMLButtonElement>("button")]
    .find(button => button.textContent === I18N.settings.openReleaseRecovery)!.click());
}

it("opens the fixed releases page without any update check", async () => {
  vi.mocked(appOpenReleases).mockResolvedValue(undefined);
  await render(); await openReleases();
  expect(appOpenReleases).toHaveBeenCalledTimes(1);
  expect(host.querySelector(".settings-toast")).toBeNull();
});

it("reports a Releases-open failure as a sanitized toast and allows retry", async () => {
  vi.mocked(appOpenReleases).mockRejectedValueOnce(new Error("private launch failure")).mockResolvedValue(undefined);
  await render(); await openReleases();
  expect(host.querySelector('.settings-toast[role="alert"]')?.textContent).toBe(I18N.settings.openUpdateFailed);
  expect(host.textContent).not.toContain("private launch failure");
  await openReleases();
  expect(appOpenReleases).toHaveBeenCalledTimes(2);
  expect(host.querySelector(".settings-toast")).toBeNull();
});
