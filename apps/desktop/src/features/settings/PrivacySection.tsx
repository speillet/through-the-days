// How the journal is protected (D-004, D-006, D-003, D-009), stated accurately:
// the live journal relies on macOS, backups are encrypted separately, nothing is
// uploaded without exact AI consent, copies kept by Time Machine or a sync service are outside the app's
// reach, and deleting is not forensic erasure. Local weekly summaries can be cleared
// here; backups made before that still contain them. SettingsView renders the h2.

import { useStartup } from '../../state/startup';
import { BACKUPS_KEPT } from '../../domain/backup';
import '../backup/backup.css';
import {useState} from 'react';
import {useReadingPort,toCommandError} from '../../api/client';
import {Button} from '../../components/Button';
import {Notice} from '../../components/Notice';

export function PrivacySection() {
  const api=useReadingPort();const [cleared,setCleared]=useState(false);const [error,setError]=useState<string|null>(null);
  async function clearSummaries(){setCleared(false);setError(null);try{await api.clearReadingSummaries();setCleared(true);}catch(caught){setError(toCommandError(caught).message);}}
  const dataLocation = useStartup().status?.dataLocation ?? null;
  return (
    <div className="settings-stack privacy">
      <div className="privacy__block">
        <h3 className="backup-group__title">Your journal on this Mac</h3>
        <p className="settings-text">
          Your journal is stored in the app’s data folder on this Mac
          {dataLocation ? (
            <>
              : <span className="data-location">{dataLocation}</span>
            </>
          ) : (
            '.'
          )}
        </p>
        <p className="settings-text">
          It is protected by your macOS account and by the Mac’s disk protections. The app does not encrypt this live
          journal itself, and it cannot tell whether FileVault disk encryption is turned on. You can check in System
          Settings, under Privacy &amp; Security.
        </p>
      </div>

      <div className="privacy__block">
        <h3 className="backup-group__title">Encrypted backups</h3>
        <p className="settings-text">
          Backups are separate copies of the journal, encrypted with your backup passphrase. A backup file and its
          passphrase are enough to restore it on any Mac, so keep the passphrase private.
        </p>
      </div>

      <div className="privacy__block">
        <h3 className="backup-group__title">Offline and private</h3>
        <p className="settings-text">
          The app works offline. It has no account and sends no analytics. Your writing stays on this Mac unless you
          explicitly send selected text for optional AI assistance. The app never uploads your backups.
        </p>
      </div>

      <div className="privacy__block">
        <h3 className="backup-group__title">Optional AI assistance</h3>
        <p className="settings-text">
          AI assistance is off unless you save an API key for a provider. The key stays in macOS Keychain on this Mac and
          is never saved in the journal or backups. Saving it sends one check to the provider, with no journal content.
        </p>
        <p className="settings-text">
          For corrections, your chosen provider (Claude, OpenAI or OpenRouter) receives one writing field.
          OpenRouter forwards that field to the model provider named in the preview.
          OpenAI receives only the current CBT answer and stage for
          worksheet prompts. Journal analysis sends only the selected saved text fields and their displayed date,
          Morning/Evening slot and field labels for the requested CBT, ACT or Both approach, with the app’s instructions.
        </p>
        <p className="settings-text">
          Each send has a fresh preview naming the provider and model, showing exactly what will be sent and its length.
          Nothing is sent until you agree. The provider’s own retention rules then apply to that text.
        </p>
        <p className="settings-text">
          Writing corrections, worksheet prompts, CBT journal analysis, ACT/Both journal analysis and Ask My Journal each need their own
          passing model checks. Connecting a provider does not enable every feature, and these checks do not establish
          clinical effectiveness.
        </p>
        <p className="settings-text">
          Accepted corrections are saved as your own writing, without an AI mark.
        </p>
        <p className="settings-text">
          Worksheet and practice replies stay temporary unless you explicitly save a worksheet prompt or accept selected journal analysis as
          a practice path. Only that selected material, including its quotes and AI authorship, is saved in the journal
          and included in encrypted backups.
        </p>
        <p className="settings-text">
          Saved worksheet prompts remain in correction history even after you edit or delete the current prompt, until
          the worksheet is permanently deleted. Clear saved AI material removes generated path content from its current
          and historical records while keeping your authored targets, notes and exercise answers. Earlier backups can
          still contain that material until those backups are removed.
        </p>
        <p className="settings-text">
          The app keeps a record of each AI request on this Mac: when it ran, the provider, the model and its outcome,
          never the key or your writing. These records stay outside the journal and are not backed up or restored.
        </p>
      </div>

      <div className="privacy__block">
        <h3 className="backup-group__title">Deleting journal records</h3>
        <p className="settings-text">
          Looking Back searches saved, permitted journal fields on this Mac. Pinned memory cards keep your chosen
          title and a link to the source, without copying its excerpt. A changed, excluded or deleted source stops
          displaying its old quote. Hiding a card keeps its title and link; removing it deletes the card and title.
          Encrypted backups include these local cards. Search requests and temporary search indexes are not saved.
        </p>
        <p className="settings-text">
          Ask My Journal sends only the question and selected dated passages after a new preview and consent.
          Answers stay temporary unless you save selected interpretations under a separate title. Saved answers keep
          review choices and source links, without the question, search words, raw reply or copied quotations.
          Changed or excluded sources hide the old answer and excerpts. Saved answers are included in encrypted backups;
          deleting an answer preserves your original writing. Content-free retry identities remain until app data is erased.
        </p>
        <p className="settings-text">
          Deleted entries, CBT thought records, ACT reflections, action plans and practice paths stay in their respective
          trash for 30 days. You can restore them during that time or explicitly delete them permanently. After that,
          their retained content and correction history are removed from the journal on this Mac.
        </p>
        <p className="settings-text">
          Backups follow their own rule: the {BACKUPS_KEPT} most recent backups are kept, whatever their dates. A backup
          made before you deleted a record can still contain it and its history until that backup is removed, or until
          you delete the backup file yourself.
        </p>
        <p className="settings-text">
          Time Machine and other backups of this Mac keep their own copies of your journal, unencrypted unless the backup
          disk is encrypted. Deleting records or erasing app data doesn’t remove those copies, nor the copies that a
          service such as iCloud Drive keeps when it syncs your backup folder.
        </p>
        <p className="settings-text">
          Deleting is not forensic erasure: traces of deleted writing can remain on the disk until macOS overwrites
          them.
        </p>
      </div>

      <div className="privacy__block">
        <h3 className="backup-group__title">Generated reading information</h3>
        <p className="settings-text">
          Clear local weekly summaries whenever you like. Your original writing, weekly notes and private milestones are
          kept. The search index is temporary and rebuilt from saved entries for each query.
        </p>
        <p className="settings-text">
          Backups made before you clear summaries still contain them until those backups are removed.
        </p>
        <Button onClick={() => void clearSummaries()}>Clear local summaries</Button>
        {cleared ? <p role="status">Local summaries cleared.</p> : null}
        {error ? <Notice tone="error">{error}</Notice> : null}
      </div>
    </div>
  );
}
