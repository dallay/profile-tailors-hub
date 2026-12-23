-- Rollback for migration 2026_12_23_000000_social_visibility (step 2 of
-- docs/architecture/social-ownership-and-accounts.md). Migrations are forward-only, so this
-- runs by hand or from a later migration, after the code that writes these columns is reverted.
-- The reverted code keeps working before this runs too: the insert shim fills created_by.
-- Every row is private at this step, so dropping visibility loses nothing.
DROP TRIGGER IF EXISTS posts_created_by ON posts;
DROP TRIGGER IF EXISTS media_files_created_by ON media_files;
DROP TRIGGER IF EXISTS social_connections_created_by ON social_connections;
DROP TRIGGER IF EXISTS social_posting_schedules_created_by ON social_posting_schedules;
DROP FUNCTION IF EXISTS social_created_by();
ALTER TABLE posts DROP CONSTRAINT IF EXISTS posts_workspace_fkey,
    DROP COLUMN IF EXISTS visibility, DROP COLUMN IF EXISTS created_by, DROP COLUMN IF EXISTS updated_by;
ALTER TABLE media_files DROP CONSTRAINT IF EXISTS media_files_workspace_fkey,
    DROP COLUMN IF EXISTS visibility, DROP COLUMN IF EXISTS created_by, DROP COLUMN IF EXISTS updated_by;
ALTER TABLE social_connections DROP CONSTRAINT IF EXISTS social_connections_workspace_fkey,
    DROP COLUMN IF EXISTS visibility, DROP COLUMN IF EXISTS created_by, DROP COLUMN IF EXISTS updated_by;
ALTER TABLE social_posting_schedules DROP CONSTRAINT IF EXISTS social_posting_schedules_workspace_fkey,
    DROP COLUMN IF EXISTS visibility, DROP COLUMN IF EXISTS created_by, DROP COLUMN IF EXISTS updated_by;
