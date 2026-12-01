import { credentialStateForTarget, isIndependentAsrProfile } from "../../../../lib/providers/providerCapabilities";
import type { ProviderCredentialsInput, SettingsSnapshot } from "../../../../lib/types";

/** Save first: a failed activation must never make a stored key look unsaved. */
export async function saveAndSelectProfile(
  profileId: string,
  credentials: ProviderCredentialsInput,
  save: (id: string, credentials: ProviderCredentialsInput) => Promise<SettingsSnapshot>,
  select: (id: string) => Promise<SettingsSnapshot>,
): Promise<SettingsSnapshot> {
  const saved = await save(profileId, credentials);
  const profile = saved.profiles?.find(item => item.id === profileId);
  // An independent-ASR profile can keep one stage's credentials while the
  // other is still missing; activation waits until both are usable.
  if (profile && isIndependentAsrProfile(profile) && credentialStateForTarget(profile, saved.targetLanguage) !== "present") return saved;
  return saved.activeProfileId === profileId && credentials.kind !== "textTranslation" ? saved : select(profileId);
}
