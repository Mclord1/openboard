# Recovering the private OpenBoard sync service

A service restored from an old SQLite backup must start a new dataset generation. A device that sees a different generation stops sending its old queue. The restore workflow needs the last trustworthy recovery checkpoint from outside the restored backup.

## Before an outage

- Back up the authentication and task databases using a consistent SQLite backup. Store copies outside the service host.
- Capture the recovery checkpoint from the running task database with `openboard-sync checkpoint /path/to/auth.tasks.sqlite`. Keep the newest checkpoint separately. It contains the dataset generation, cursor, task counters and deleted identifiers. It does not contain task notes or Google credentials.
- If the checkpoint still misses later assignments or deletes, verify those against a surviving source before recovery. A stale backup cannot provide this evidence by itself.

## Restore into isolation

1. Keep the sync listener stopped. Restore consistent copies of the two databases into a private directory. Never copy a running database file without its committed WAL.
2. Start the service against the restored copies with `OPENBOARD_SYNC_RECOVERY_MANIFEST` pointing to the trusted checkpoint. The startup operation revokes existing device sessions, preserves the allocation floor, re-applies known deletions and rotates the generation. A mismatched checkpoint prevents startup.
3. Remove the one-use environment setting before subsequent starts. Check the new generation and repaired data before reconnecting any user devices.

## Reconnect a device

Sign in again with Google. When Data Settings reports **Review server recovery**, export the current recovery copy if desired. **Use Restored Server Copy** saves the existing workspace and queued operations in a local recovery record before applying the snapshot. **Export Saved Recovery Copy** can retrieve that original record later. The app does not replay old-generation edits. Review the saved data and deliberately reapply changes.

## Workspace configuration and imports

Labels, modules, cycles, pins, lane configuration and merge or replace imports are written locally as one pending workspace batch. Start the batch after earlier edits have synced or been reviewed. More configuration changes can join it while offline. Once the app prepares the batch for upload, the stored payload stays fixed for safe retries. Other sync writes wait until the batch has synced or been reviewed.

The server accepts a batch only if its starting cursor still matches the shared workspace. A concurrent shared change saves the local batch in a recovery copy and shows it in Data Settings for review. Choose **Save Draft and Keep Shared**, then review **Export Saved Recovery Copy…** before reapplying the changes you want. Replace imports save a separate local recovery copy before replacing the workspace. The workspace must fit the pilot's 16 MiB push limit.

Use a client and server that both understand workspace batches. During rollback, the checkpoint preserves task numbers and known task, project and whiteboard deletions. Configuration comes from the restored snapshot. Later configuration changes may be recoverable from a device's saved copy. An intentional import at the current revision can restore previously removed configuration, such as a cycle or label.
