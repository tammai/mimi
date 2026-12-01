import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { I18N } from "../../../../lib/i18n";
import {
  testProfileConnection,
  type ConnectionCheckStage,
  type ConnectionDiagnostic,
} from "../../../../lib/ipc";
import {
  credentialErrorMessage,
  diagnosticCopy,
} from "../../../../lib/providers/connectionDiagnostics";
import type {
  ProviderCredentialsInput,
  ServiceProfile,
  SessionStateEvent,
  SettingsSnapshot,
  SourceLanguage,
} from "../../../../lib/types";

const CONNECTION_CHECK_TIMEOUT_MS = 30_000;

type CheckStage = ConnectionCheckStage | "combined";
type CheckOutcome = {
  profileId: string;
  input: symbol;
  result: ConnectionDiagnostic | null;
  error: string | null;
};

interface ProfileConnectionChecksOptions {
  settings: Pick<SettingsSnapshot, "profiles" | "activeProfileId">;
  sessionStatusKind: SessionStateEvent["status"]["kind"];
  selectedProfile: ServiceProfile | undefined;
  actionPending: boolean;
  setPendingAction: (action: "test-connection" | null) => void;
}

/** Owns connection-check requests and results for one mounted catalog page.
 * Results belong to a profile, stage, draft identity and transport revision;
 * changed credentials/speech modes, session errors and teardown invalidate them. */
export function useProfileConnectionChecks({
  settings,
  sessionStatusKind,
  selectedProfile,
  actionPending,
  setPendingAction,
}: ProfileConnectionChecksOptions) {
  const [diagnostics, setDiagnostics] = useState<Partial<Record<CheckStage, CheckOutcome>>>({});
  const [pendingCheckStage, setPendingCheckStage] = useState<CheckStage | null>(null);
  const mounted = useRef(false);
  const checkRequest = useRef(0);
  const checkInFlight = useRef(false);
  const checkTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const profileCheckEpochs = useRef(new Map<string, number>());

  const routeKeys = useMemo(() => Object.fromEntries(
    settings.profiles.map(profile => {
      // Speech-route options change which services a check exercises.
      const route = JSON.stringify([
        profile.xaiSpeechMode ?? "voice",
        profile.speechTranslationMode ?? "simultaneous",
      ]);
      return [profile.id, { speech: route, text: route, combined: route }];
    }),
  ), [settings.profiles]);
  const routeKey = JSON.stringify(routeKeys);
  const [renderedRoutes, setRenderedRoutes] = useState({ key: routeKey, keys: routeKeys });
  const latestRouteKeys = useRef(routeKeys);
  useEffect(() => { latestRouteKeys.current = routeKeys; }, [routeKeys]);
  const [renderedSession, setRenderedSession] = useState({
    kind: sessionStatusKind,
    profileId: settings.activeProfileId,
  });

  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
      checkRequest.current += 1;
      checkInFlight.current = false;
      if (checkTimer.current !== null) clearTimeout(checkTimer.current);
    };
  }, []);

  const invalidateProfileCheck = useCallback((profileId: string, stage?: ConnectionCheckStage) => {
    const epochs = profileCheckEpochs.current;
    epochs.set(profileId, (epochs.get(profileId) ?? 0) + 1);
    setDiagnostics(current => Object.fromEntries(
      Object.entries(current).filter(([key, outcome]) =>
        outcome?.profileId !== profileId ||
        (stage && key !== stage && key !== "combined"),
      ),
    ));
  }, []);

  if (renderedRoutes.key !== routeKey) {
    const previous = renderedRoutes.keys;
    setRenderedRoutes({ key: routeKey, keys: routeKeys });
    setDiagnostics(current => Object.fromEntries(
      Object.entries(current).filter(([stage, outcome]) =>
        outcome &&
        previous[outcome.profileId]?.[stage as CheckStage] ===
          routeKeys[outcome.profileId]?.[stage as CheckStage],
      ),
    ));
  }

  useEffect(() => {
    if (sessionStatusKind !== "error") return;
    const epochs = profileCheckEpochs.current;
    epochs.set(settings.activeProfileId, (epochs.get(settings.activeProfileId) ?? 0) + 1);
  }, [sessionStatusKind, settings.activeProfileId]);

  if (renderedSession.kind !== sessionStatusKind ||
    renderedSession.profileId !== settings.activeProfileId) {
    setRenderedSession({ kind: sessionStatusKind, profileId: settings.activeProfileId });
    if (sessionStatusKind === "error") {
      setDiagnostics(current => Object.fromEntries(
        Object.entries(current).filter(([, outcome]) =>
          outcome?.profileId !== settings.activeProfileId,
        ),
      ));
    }
  }

  const handleConnectionCheck = (
    input: symbol,
    stage?: ConnectionCheckStage,
    credentials?: ProviderCredentialsInput,
    sourceLanguage?: SourceLanguage,
  ) => {
    if (!selectedProfile || actionPending || checkInFlight.current) return;
    checkInFlight.current = true;
    const profileId = selectedProfile.id;
    const key = stage ?? "combined";
    const publish = (result: ConnectionDiagnostic | null, error: string | null) =>
      setDiagnostics(current => ({
        ...current,
        [key]: { profileId, input, result, error },
      }));
    const request = ++checkRequest.current;
    const epoch = profileCheckEpochs.current.get(profileId) ?? 0;
    const checkedRouteKey = routeKeys[profileId]?.[key];
    const canPublish = () => mounted.current &&
      request === checkRequest.current &&
      checkedRouteKey === latestRouteKeys.current[profileId]?.[key] &&
      epoch === (profileCheckEpochs.current.get(profileId) ?? 0);

    setPendingAction("test-connection");
    setPendingCheckStage(key);
    setDiagnostics(current => ({ ...current, [key]: undefined }));
    checkTimer.current = setTimeout(() => {
      if (!mounted.current || request !== checkRequest.current) return;
      const publishTimeout = canPublish();
      checkRequest.current += 1;
      checkInFlight.current = false;
      checkTimer.current = null;
      if (publishTimeout) publish(null, I18N.settings.profileCheckTimedOut);
      setPendingCheckStage(null);
      setPendingAction(null);
    }, CONNECTION_CHECK_TIMEOUT_MS);

    void (sourceLanguage
      ? testProfileConnection(profileId, stage, credentials, sourceLanguage)
      : credentials
        ? testProfileConnection(profileId, stage, credentials)
        : stage
          ? testProfileConnection(profileId, stage)
          : testProfileConnection(profileId))
      .then(result => {
        if (canPublish()) publish(result, null);
      })
      .catch((error: unknown) => {
        if (canPublish()) {
          publish(null, credentialErrorMessage(error) ??
            `${diagnosticCopy().unavailable}: ${diagnosticCopy().checkFailed}`);
        }
      })
      .finally(() => {
        if (mounted.current && request === checkRequest.current) {
          if (checkTimer.current !== null) clearTimeout(checkTimer.current);
          checkTimer.current = null;
          checkInFlight.current = false;
          setPendingCheckStage(null);
          setPendingAction(null);
        }
      });
  };

  return { diagnostics, pendingCheckStage, invalidateProfileCheck, handleConnectionCheck };
}
