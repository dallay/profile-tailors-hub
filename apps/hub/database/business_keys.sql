DO
$migration$
DECLARE
item record;
    entity_name
text;
BEGIN
    -- Explicit ownership also covers non-FK references and composite keys.
    CREATE
TEMP TABLE key_columns ON COMMIT DROP
AS
SELECT table_name  AS relation,
       column_name AS field,
       CASE column_name
           WHEN 'id' THEN table_name
           WHEN 'workspace_id' THEN 'workspaces'
           WHEN 'user_id' THEN 'users'
           WHEN 'archived_by' THEN 'users'
           WHEN 'personal_user_id' THEN 'users'
           WHEN 'actor_id' THEN 'users'
           WHEN 'subject_id' THEN 'audit_subject'
           WHEN 'post_id' THEN 'posts'
           WHEN 'media_id' THEN 'media_files'
           WHEN 'collection_id' THEN 'link_collections'
           WHEN 'default_domain_id' THEN 'link_domains'
           WHEN 'domain_id' THEN 'newsletter_domains'
           WHEN 'publication_id' THEN 'newsletter_publications'
           WHEN 'campaign_id' THEN 'newsletter_campaigns'
           WHEN 'subscriber_id' THEN 'newsletter_subscribers'
           WHEN 'referred_by' THEN 'newsletter_subscribers'
           WHEN 'sequence_id' THEN 'newsletter_sequences'
           WHEN 'step_id' THEN 'newsletter_sequence_steps'
           WHEN 'run_id' THEN 'newsletter_sequence_runs'
           WHEN 'template_id' THEN 'newsletter_templates'
           END     AS entity
FROM information_schema.columns
WHERE table_schema = current_schema()
  AND data_type IN ('integer', 'bigint')
  AND (column_name LIKE '%id' OR column_name IN ('archived_by', 'referred_by'))
  AND column_name <> 'event_id'
  AND table_name IN (
                     'users', 'sessions', 'workspaces', 'workspace_activity', 'workspace_invitations',
                     'workspace_memberships',
                     'posts', 'publications', 'publication_attempts', 'media_files', 'media_blobs',
                     'social_connections',
                     'social_posting_schedules', 'social_posting_schedule_slots', 'short_links', 'link_collections',
                     'link_domains', 'link_workspace_preferences', 'platform_administrators', 'platform_audit',
                     'waitlist_entries',
                     'newsletter_campaigns', 'newsletter_confirmation_messages', 'newsletter_deliveries',
                     'newsletter_domains',
                     'newsletter_provider_accounts', 'newsletter_provider_suppressions',
                     'newsletter_publication_senders',
                     'newsletter_publications', 'newsletter_recommendations', 'newsletter_segments',
                     'newsletter_sequence_runs',
                     'newsletter_sequence_step_runs', 'newsletter_sequence_steps', 'newsletter_sequences',
                     'newsletter_subscribers', 'newsletter_templates'
    );

-- Allocate in legacy order so existing pagination and default-publication selection remain stable.
FOR item IN
SELECT DISTINCT relation
FROM key_columns
WHERE field = 'id' LOOP
        EXECUTE format('INSERT INTO business_keys(entity,legacy) SELECT %L,id FROM %I ORDER BY id',
                       item.relation,item.relation);
IF
EXISTS (SELECT FROM information_schema.columns WHERE table_schema=current_schema()
                   AND table_name=item.relation AND column_name='id' AND is_identity='YES') THEN
            EXECUTE format('ALTER TABLE %I ALTER COLUMN id DROP IDENTITY',item.relation);
END IF;
EXECUTE format('ALTER TABLE %I ALTER COLUMN id DROP DEFAULT', item.relation);
END LOOP;
INSERT INTO business_keys(entity, legacy)
SELECT DISTINCT CASE WHEN action ='administrator.granted' THEN 'users' ELSE 'waitlist_entries' END, subject_id
FROM platform_audit
WHERE subject_id IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO business_keys(entity, legacy)
SELECT DISTINCT 'users', user_id
FROM sessions
WHERE user_id IS NOT NULL ON CONFLICT DO NOTHING;

FOREACH
entity_name IN ARRAY ARRAY['workspace_id','personal_workspace_id','account_id'] LOOP
        INSERT INTO business_keys(entity,legacy)
SELECT DISTINCT CASE WHEN entity_name = 'account_id' THEN 'users' ELSE 'workspaces' END,
                (payload ->>entity_name) ::bigint
FROM outbox_events
WHERE jsonb_typeof(payload - > entity_name) = 'number' ON CONFLICT DO NOTHING;
UPDATE outbox_events
SET payload=jsonb_set(payload, ARRAY[entity_name],
                      to_jsonb(pg_temp.business_key(
                              CASE WHEN entity_name = 'account_id' THEN 'users' ELSE 'workspaces' END,
                              (payload ->>entity_name)::bigint)))
WHERE jsonb_typeof(payload - > entity_name) = 'number';
END LOOP;
UPDATE outbox_events
SET stream_id='workspace:' || (payload ->>'workspace_id')
WHERE kind IN ('workspaces.changed.v1', 'newsletters.changed.v1');
UPDATE outbox_events
SET stream_id=payload ->>'account_id'
WHERE kind='identity.account_registered.v1';

CREATE
TEMP TABLE saved_keys ON COMMIT DROP
AS
SELECT conrelid::regclass AS relation, conname, pg_get_constraintdef(oid) AS definition
FROM pg_constraint
WHERE contype = 'f'
  AND conrelid IN (SELECT relation::regclass FROM key_columns);
FOR item IN
SELECT *
FROM saved_keys LOOP EXECUTE format('ALTER TABLE %s DROP CONSTRAINT %I',item.relation,item.conname);
END LOOP;
    -- Audit subjects are polymorphic. A user and waitlist entry can have the same legacy number.
ALTER TABLE platform_audit ALTER COLUMN subject_id TYPE uuid USING pg_temp.business_key(
        CASE WHEN action='administrator.granted' THEN 'users' ELSE 'waitlist_entries' END,subject_id);
FOR item IN
SELECT relation,
       string_agg(format(
                          'ALTER COLUMN %I TYPE uuid USING pg_temp.business_key(%L,%I)', field, entity, field),
                  ', ') AS changes
FROM key_columns
WHERE entity <> 'audit_subject'
GROUP BY relation LOOP
        EXECUTE format('ALTER TABLE %I %s',item.relation,item.changes);
END LOOP;
FOR item IN
SELECT relation
FROM key_columns
WHERE field = 'id' LOOP
        EXECUTE format('ALTER TABLE %I ALTER COLUMN id SET DEFAULT uuidv7(),
                        ADD CHECK (uuid_extract_version(id) IS NOT DISTINCT FROM 7)',item.relation);
END LOOP;
FOR item IN
SELECT *
FROM saved_keys LOOP EXECUTE format('ALTER TABLE %s ADD CONSTRAINT %I %s',item.relation,item.conname,item.definition);
END LOOP;
END $migration$
