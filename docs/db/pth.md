# Profile Tailors Database

## Database overview

This database stores the information Profile Tailors needs to manage workspaces and create and publish content. Most product data belongs to a workspace, which keeps each team's information organized separately. Users can be connected to workspaces through memberships.

The tables are grouped around these main parts of the product:

- **Workspaces and access:** `workspaces`, `users`, memberships, invitations, and audit records track teams, their members, and important actions.
- **Social publishing:** social accounts and connections, posts, publishing schedules, publication attempts, and transfer requests support preparing and publishing social content.
- **Ideas and media:** ideas, groups, tags, and templates help organize content plans. Media files and blobs store uploaded media, while link tables attach media and tags to ideas or posts.
- **Newsletters:** publications, subscribers, campaigns, and templates support newsletter creation and delivery. Related tables track segments, automations, imports, sending domains, provider settings, and delivery results.
- **Short links:** collections, short links, domains, and workspace preferences support creating and managing links.
- **Application support:** sessions, cache, migrations, jobs, and workflow tables support login state, background work, and application operations.

In the diagram, each relationship line connects related tables. Its label shows the field or fields in the first table and the matching field or fields in the related table; `→` separates the two sides. When a relationship lists several fields, they match in order. Workspace and publication fields in these relationships help keep related records tied to the correct workspace or newsletter publication.

```mermaid
classDiagram
direction BT
class cache {
   text value
   timestamp(6) expiration
   varchar(255) key
}
class cache_locks {
   varchar(255) owner
   timestamp(6) expiration
   varchar(255) key
}
class failed_jobs {
   varchar(36) job_id
   varchar(255) connection
   varchar(255) queue
   text payload
   text error
   timestamp(6) failed_at
   bigint id
}
class idea_groups {
   uuid workspace_id
   text name
   text preset
   bigint position
   uuid created_by
   bigint created_at
   uuid id
}
class idea_media {
   uuid workspace_id
   uuid media_id
   uuid idea_id
   smallint position
}
class idea_tag_links {
   uuid workspace_id
   uuid idea_id
   uuid tag_id
}
class idea_tags {
   uuid workspace_id
   text name
   text color
   uuid created_by
   bigint created_at
   uuid id
}
class idea_templates {
   uuid workspace_id
   uuid created_by
   uuid updated_by
   text visibility
   text title
   text icon
   text description
   text body
   bigint revision
   bigint created_at
   bigint updated_at
   uuid id
}
class ideas {
   uuid workspace_id
   uuid created_by
   uuid updated_by
   text visibility
   varchar(64) request_key
   text title
   text body
   uuid group_id
   bigint position
   bigint revision
   text source_url
   bigint created_at
   bigint updated_at
   uuid id
}
class job_batch_jobs {
   varchar(16) status
   varchar(36) batch_id
   varchar(36) job_id
}
class job_batches {
   varchar(255) name
   integer total_jobs
   integer pending_jobs
   integer failed_jobs
   text options
   timestamp(6) created_at
   timestamp(6) cancelled_at
   timestamp(6) finished_at
   varchar(36) id
}
class jobs {
   varchar(255) queue
   text payload
   integer attempts
   timestamp(6) reserved_at
   timestamp(6) available_at
   timestamp(6) created_at
   bigint id
}
class link_collections {
   uuid workspace_id
   varchar(120) name
   bigint created_at
   bigint updated_at
   uuid id
}
class link_domains {
   uuid workspace_id
   varchar(253) domain_name
   varchar(300) verification_host
   char(32) verification_token
   text status
   bigint created_at
   bigint updated_at
   bigint verified_at
   uuid id
}
class link_workspace_preferences {
   uuid default_domain_id
   bigint updated_at
   uuid workspace_id
}
class media_blobs {
   bytea content
   text mime
   uuid workspace_id
   text digest
}
class media_files {
   uuid workspace_id
   uuid user_id
   text digest
   text name
   text visibility
   uuid created_by
   uuid updated_by
   text provider
   text provider_id
   text credit_name
   text credit_url
   uuid id
}
class migrations {
   varchar(255) migration
   integer batch
   integer id
}
class newsletter_campaigns {
   uuid workspace_id
   varchar(200) subject
   text body
   bigint revision
   bigint created_at
   bigint updated_at
   text state
   uuid publication_id
   boolean is_automation
   text body_format
   jsonb body_document
   bigint confirmed_at
   uuid confirmed_by
   bigint confirmed_revision
   text audience_rule
   integer recipient_count
   text sender_from_name
   text sender_from_email
   uuid sender_domain_id
   uuid id
}
class newsletter_confirmation_messages {
   uuid subscriber_id
   text recipient_encrypted
   text confirmation_digest
   text token_encrypted
   text send_state
   bigint claimed_at
   integer attempts
   bigint retry_at
   text provider_ref
}
class newsletter_deliveries {
   text state
   bigint claimed_at
   text provider_ref
   text provider_message_id
   text provider_outcome
   text reconciliation_cursor
   text reconciliation_match
   boolean reconciliation_ambiguous
   boolean reconciliation_complete
   bigint reconciliation_checked_at
   integer attempts
   bigint retry_at
   text reconciliation_cursor_history
   uuid publication_id
   text pre_io_claim_ref
   uuid campaign_id
   uuid subscriber_id
}
class newsletter_delivery_correlations {
   text recipient_encrypted
   text provider_message_id
   text provider_outcome
   text provider_ref
}
class newsletter_dispatch_monitor {
   bigint last_started_at
   bigint last_succeeded_at
   bigint last_failed_at
   smallint id
}
class newsletter_domains {
   uuid workspace_id
   varchar(32) provider
   varchar(128) provider_domain_id
   varchar(253) domain_name
   varchar(64) region
   varchar(32) status
   jsonb records
   bigint created_at
   bigint updated_at
   uuid id
}
class newsletter_global_suppressions {
   text reason
   bigint created_at
   varchar(254) email
}
class newsletter_legacy_unsubscribe {
   uuid subscriber_id
   uuid workspace_id
   bigint legacy_workspace
   bigint legacy_subscriber
}
class newsletter_provider_accounts {
   uuid workspace_id
   varchar(32) provider
   text encrypted_key
   varchar(4) key_last_four
   bigint created_at
   bigint updated_at
   uuid id
}
class newsletter_provider_events {
   varchar(32) event_type
   bigint received_at
   varchar(128) event_id
}
class newsletter_provider_suppressions {
   text reason
   bigint created_at
   uuid workspace_id
   uuid subscriber_id
}
class newsletter_publication_senders {
   uuid workspace_id
   varchar(120) from_name
   varchar(254) from_email
   uuid domain_id
   bigint updated_at
   uuid publication_id
}
class newsletter_publications {
   uuid workspace_id
   varchar(120) name
   bigint created_at
   bigint updated_at
   text description
   varchar(7) accent_color
   boolean public_enabled
   text language
   uuid id
}
class newsletter_recommendations {
   uuid workspace_id
   uuid publication_id
   varchar(120) name
   text url
   varchar(500) description
   boolean enabled
   smallint position
   bigint created_at
   bigint updated_at
   uuid id
}
class newsletter_segments {
   uuid workspace_id
   uuid publication_id
   varchar(120) name
   text status
   varchar(500) consent_source
   bigint created_at
   bigint updated_at
   uuid id
}
class newsletter_sequence_runs {
   uuid workspace_id
   uuid publication_id
   uuid sequence_id
   uuid subscriber_id
   text status
   smallint current_step
   uuid workflow_run_id
   bigint started_at
   bigint finished_at
   text error
   uuid id
}
class newsletter_sequence_step_runs {
   uuid campaign_id
   uuid sequence_id
   uuid publication_id
   uuid run_id
   uuid step_id
}
class newsletter_sequence_steps {
   uuid sequence_id
   uuid publication_id
   smallint position
   text kind
   uuid template_id
   smallint delay_days
   bigint created_at
   uuid id
}
class newsletter_sequences {
   uuid workspace_id
   uuid publication_id
   varchar(120) name
   text trigger
   text status
   bigint created_at
   bigint updated_at
   bigint activated_at
   uuid id
}
class newsletter_subscriber_imports {
   uuid workspace_id
   uuid publication_id
   uuid created_by
   text status
   varchar(255) file_name
   varchar(120) email_column
   varchar(120) status_column
   varchar(500) consent_source
   boolean permission_confirmed
   integer total_rows
   integer eligible_rows
   integer imported_rows
   integer duplicate_rows
   integer existing_rows
   integer unsubscribed_rows
   integer suppressed_rows
   integer non_sendable_rows
   integer invalid_rows
   integer processed_rows
   jsonb staged_payload
   jsonb row_errors
   uuid workflow_run_id
   bigint preview_expires_at
   bigint created_at
   bigint started_at
   bigint finished_at
   uuid id
}
class newsletter_subscribers {
   uuid workspace_id
   varchar(254) email
   varchar(500) consent_source
   bigint consented_at
   text status
   bigint unsubscribed_at
   text confirmation_digest
   bigint confirmation_expires
   uuid publication_id
   text referral_code
   uuid referred_by
   bigint consent_generation
   uuid id
}
class newsletter_templates {
   uuid workspace_id
   uuid publication_id
   varchar(120) name
   varchar(200) subject
   text body
   bigint created_at
   bigint updated_at
   uuid id
}
class outbox_events {
   varchar(150) kind
   varchar(150) stream_id
   jsonb payload
   timestamp with time zone occurred_at
   timestamp with time zone available_at
   integer attempts
   timestamp with time zone dispatched_at
   timestamp with time zone failed_at
   bigint id
}
class platform_administrators {
   uuid user_id
}
class platform_audit {
   uuid actor_id
   text action
   uuid subject_id
   bigint occurred_at
   uuid id
}
class post_media {
   uuid workspace_id
   uuid media_id
   uuid post_id
   smallint position
}
class posts {
   uuid workspace_id
   uuid user_id
   varchar(64) request_key
   text body
   bigint revision
   uuid media_id
   boolean idea
   text network
   text visibility
   uuid created_by
   uuid updated_by
   uuid id
}
class publication_attempts {
   bigint started_at
   text outcome
   uuid post_id
   integer number
}
class publications {
   text state
   bigint due_at
   text zone
   text driver
   text subject
   text external_id
   text error
   integer attempts
   bigint claimed_at
   text delivery_target
   uuid account_id
   uuid scheduled_by
   uuid workspace_id
   text network
   uuid post_id
}
class sessions {
   uuid user_id
   varchar(45) ip_address
   text user_agent
   text payload
   timestamp(6) last_activity
   varchar(255) id
}
class short_links {
   uuid workspace_id
   varchar(64) slug
   text destination
   boolean archived
   bigint expires_at
   bigint clicks
   bigint revision
   bigint created_at
   uuid collection_id
   uuid id
}
class social_account_schedule_slots {
   uuid account_id
   smallint weekday
   text local_time
}
class social_account_schedules {
   boolean enabled
   text time_zone
   uuid created_by
   uuid updated_by
   uuid account_id
}
class social_account_share_requests {
   uuid workspace_id
   uuid account_id
   uuid requested_by
   text status
   bigint requested_at
   uuid decided_by
   bigint decided_at
   uuid id
}
class social_accounts {
   uuid workspace_id
   text provider
   text provider_account_id
   text driver
   text delivery_target
   text display_name
   text avatar_url
   text scopes
   text health
   text credential
   bigint expires_at
   text visibility
   boolean members_can_publish
   uuid connected_by
   bigint connected_at
   uuid updated_by
   bigint updated_at
   bigint profile_checked_at
   uuid id
}
class social_connections {
   text driver
   text subject
   text credential
   bigint expires_at
   text delivery_target
   text visibility
   uuid created_by
   uuid updated_by
   uuid workspace_id
   uuid user_id
   text network
}
class social_posting_schedule_slots {
   uuid workspace_id
   uuid user_id
   text network
   smallint weekday
   text local_time
}
class social_posting_schedules {
   boolean enabled
   text time_zone
   text visibility
   uuid created_by
   uuid updated_by
   uuid workspace_id
   uuid user_id
   text network
}
class social_transfer_requests {
   uuid workspace_id
   uuid author_id
   boolean posts
   boolean ideas
   boolean media
   text status
   jsonb preview
   bigint requested_at
   uuid decided_by
   bigint decided_at
   uuid undone_by
   bigint undone_at
   uuid id
}
class social_transfers {
   text previous_visibility
   bigint revision
   uuid moved_by
   bigint moved_at
   text undo_outcome
   uuid request_id
   text entity
   uuid entity_id
}
class users {
   varchar(255) name
   varchar(255) email
   timestamp(6) email_verified_at
   varchar(255) password
   varchar(100) remember_token
   timestamp(6) created_at
   timestamp(6) updated_at
   uuid id
}
class waitlist_entries {
   text email
   varchar(2) locale
   boolean marketing_requested
   bigint requested_at
   text request_version
   text status
   uuid id
}
class workflow_attributes {
   varchar(255) value
   varchar(36) run_id
   varchar(255) name
}
class workflow_resumes {
   text value
   timestamp(6) created_at
   varchar(36) run_id
   varchar(255) token
   bigint number
}
class workflow_runs {
   varchar(255) workflow
   text input
   text context
   varchar(255) connection
   varchar(255) queue
   varchar(16) status
   text output
   text error
   timestamp(6) wake_at
   timestamp(6) leased_until
   varchar(36) lease_token
   timestamp(6) created_at
   timestamp(6) finished_at
   varchar(255) unique_key
   boolean purge_data
   varchar(36) id
}
class workflow_steps {
   varchar(36) run_id
   varchar(8) kind
   varchar(255) name
   varchar(16) status
   integer tries
   text output
   text error
   timestamp(6) wake_at
   timestamp(6) started_at
   timestamp(6) finished_at
   bigint id
}
class workflow_waits {
   varchar(36) run_id
   integer number
   timestamp(6) resumed_at
   varchar(255) token
}
class workspace_activity {
   bigint event_id
   uuid workspace_id
   text action
   bigint occurred_at
   uuid id
}
class workspace_invitations {
   uuid workspace_id
   varchar(254) email
   varchar(64) digest
   bigint expires_at
   varchar(16) state
   uuid id
}
class workspace_memberships {
   uuid workspace_id
   uuid user_id
   varchar(16) role
   timestamp(6) created_at
   timestamp(6) updated_at
   uuid id
}
class workspaces {
   varchar(120) name
   uuid personal_user_id
   bigint archived_at
   uuid archived_by
   timestamp(6) created_at
   timestamp(6) updated_at
   uuid id
}

failed_jobs  -->  jobs : job_id → id
idea_groups  -->  users : created_by → id
idea_groups  -->  workspaces : workspace_id → id
idea_media  -->  ideas : idea_id → id
idea_media  -->  ideas : workspace_id, idea_id → workspace_id, id
idea_media  -->  media_files : workspace_id, media_id → workspace_id, id
idea_media  -->  workspaces : workspace_id → id
idea_tag_links  -->  idea_tags : workspace_id, tag_id → workspace_id, id
idea_tag_links  -->  ideas : idea_id → id
idea_tag_links  -->  ideas : workspace_id, idea_id → workspace_id, id
idea_tag_links  -->  workspaces : workspace_id → id
idea_tags  -->  users : created_by → id
idea_tags  -->  workspaces : workspace_id → id
idea_templates  -->  users : updated_by → id
idea_templates  -->  users : created_by → id
idea_templates  -->  workspaces : workspace_id → id
ideas  -->  idea_groups : workspace_id, group_id → workspace_id, id
ideas  -->  users : created_by → id
ideas  -->  users : updated_by → id
ideas  -->  workspaces : workspace_id → id
job_batch_jobs  -->  jobs : job_id → id
link_collections  -->  workspaces : workspace_id → id
link_domains  -->  workspaces : workspace_id → id
link_workspace_preferences  -->  link_domains : default_domain_id, workspace_id → id, workspace_id
link_workspace_preferences  -->  workspaces : workspace_id → id
media_blobs  -->  workspaces : workspace_id → id
media_files  -->  media_blobs : workspace_id, digest
media_files  -->  users : created_by → id
media_files  -->  users : user_id → id
media_files  -->  users : updated_by → id
media_files  -->  workspaces : workspace_id → id
newsletter_campaigns  -->  newsletter_publications : publication_id, workspace_id → id, workspace_id
newsletter_campaigns  -->  users : confirmed_by → id
newsletter_campaigns  -->  workspaces : workspace_id → id
newsletter_confirmation_messages  -->  newsletter_subscribers : subscriber_id → id
newsletter_deliveries  -->  newsletter_campaigns : campaign_id, publication_id → id, publication_id
newsletter_deliveries  -->  newsletter_subscribers : subscriber_id, publication_id → id, publication_id
newsletter_domains  -->  workspaces : workspace_id → id
newsletter_legacy_unsubscribe  -->  newsletter_subscribers : subscriber_id, workspace_id → id, workspace_id
newsletter_legacy_unsubscribe  -->  workspaces : workspace_id → id
newsletter_provider_accounts  -->  workspaces : workspace_id → id
newsletter_provider_suppressions  -->  newsletter_subscribers : subscriber_id, workspace_id → id, workspace_id
newsletter_provider_suppressions  -->  workspaces : workspace_id → id
newsletter_publication_senders  -->  newsletter_domains : domain_id, workspace_id → id, workspace_id
newsletter_publication_senders  -->  newsletter_publications : publication_id, workspace_id → id, workspace_id
newsletter_publication_senders  -->  workspaces : workspace_id → id
newsletter_publications  -->  workspaces : workspace_id → id
newsletter_recommendations  -->  newsletter_publications : publication_id, workspace_id → id, workspace_id
newsletter_recommendations  -->  workspaces : workspace_id → id
newsletter_segments  -->  newsletter_publications : publication_id, workspace_id → id, workspace_id
newsletter_segments  -->  workspaces : workspace_id → id
newsletter_sequence_runs  -->  newsletter_publications : publication_id, workspace_id → id, workspace_id
newsletter_sequence_runs  -->  newsletter_sequences : sequence_id, publication_id → id, publication_id
newsletter_sequence_runs  -->  newsletter_subscribers : subscriber_id, publication_id → id, publication_id
newsletter_sequence_runs  -->  workflow_runs : workflow_run_id → id
newsletter_sequence_runs  -->  workspaces : workspace_id → id
newsletter_sequence_step_runs  -->  newsletter_campaigns : campaign_id, publication_id → id, publication_id
newsletter_sequence_step_runs  -->  newsletter_sequence_runs : run_id, sequence_id, publication_id → id, sequence_id, publication_id
newsletter_sequence_step_runs  -->  newsletter_sequence_steps : step_id, sequence_id → id, sequence_id
newsletter_sequence_steps  -->  newsletter_sequences : sequence_id, publication_id → id, publication_id
newsletter_sequence_steps  -->  newsletter_templates : template_id, publication_id → id, publication_id
newsletter_sequences  -->  newsletter_publications : publication_id, workspace_id → id, workspace_id
newsletter_sequences  -->  workspaces : workspace_id → id
newsletter_subscriber_imports  -->  newsletter_publications : publication_id, workspace_id → id, workspace_id
newsletter_subscriber_imports  -->  users : created_by → id
newsletter_subscriber_imports  -->  workflow_runs : workflow_run_id → id
newsletter_subscriber_imports  -->  workspaces : workspace_id → id
newsletter_subscribers  -->  newsletter_publications : publication_id, workspace_id → id, workspace_id
newsletter_subscribers  -->  newsletter_subscribers : referred_by, publication_id → id, publication_id
newsletter_subscribers  -->  workspaces : workspace_id → id
newsletter_templates  -->  newsletter_publications : publication_id, workspace_id → id, workspace_id
newsletter_templates  -->  workspaces : workspace_id → id
platform_administrators  -->  users : user_id → id
platform_audit  -->  users : actor_id → id
post_media  -->  media_files : workspace_id, media_id → workspace_id, id
post_media  -->  posts : workspace_id, post_id → workspace_id, id
post_media  -->  posts : post_id → id
post_media  -->  workspaces : workspace_id → id
posts  -->  media_files : workspace_id, media_id → workspace_id, id
posts  -->  users : user_id → id
posts  -->  users : created_by → id
posts  -->  users : updated_by → id
posts  -->  workspaces : workspace_id → id
publication_attempts  -->  posts : post_id → id
publication_attempts  -->  publications : post_id
publications  -->  posts : post_id → id
publications  -->  posts : workspace_id, network, post_id → workspace_id, network, id
publications  -->  social_accounts : account_id → id
publications  -->  social_accounts : workspace_id, network, account_id → workspace_id, provider, id
publications  -->  users : scheduled_by → id
publications  -->  workspaces : workspace_id → id
sessions  -->  users : user_id → id
short_links  -->  link_collections : collection_id, workspace_id → id, workspace_id
short_links  -->  workspaces : workspace_id → id
social_account_schedule_slots  -->  social_account_schedules : account_id
social_account_schedules  -->  social_accounts : account_id → id
social_account_schedules  -->  users : updated_by → id
social_account_schedules  -->  users : created_by → id
social_account_share_requests  -->  social_accounts : account_id → id
social_account_share_requests  -->  users : decided_by → id
social_account_share_requests  -->  users : requested_by → id
social_account_share_requests  -->  workspaces : workspace_id → id
social_accounts  -->  users : connected_by → id
social_accounts  -->  users : updated_by → id
social_accounts  -->  workspace_memberships : workspace_id, connected_by → workspace_id, user_id
social_accounts  -->  workspaces : workspace_id → id
social_connections  -->  users : updated_by → id
social_connections  -->  users : created_by → id
social_connections  -->  users : user_id → id
social_connections  -->  workspace_memberships : workspace_id, user_id
social_connections  -->  workspaces : workspace_id → id
social_posting_schedule_slots  -->  social_posting_schedules : workspace_id, user_id, network
social_posting_schedule_slots  -->  users : user_id → id
social_posting_schedule_slots  -->  workspaces : workspace_id → id
social_posting_schedules  -->  users : updated_by → id
social_posting_schedules  -->  users : user_id → id
social_posting_schedules  -->  users : created_by → id
social_posting_schedules  -->  workspace_memberships : workspace_id, user_id
social_posting_schedules  -->  workspaces : workspace_id → id
social_transfer_requests  -->  users : decided_by → id
social_transfer_requests  -->  users : author_id → id
social_transfer_requests  -->  users : undone_by → id
social_transfer_requests  -->  workspaces : workspace_id → id
social_transfers  -->  social_transfer_requests : request_id → id
social_transfers  -->  users : moved_by → id
workspace_activity  -->  workspaces : workspace_id → id
workspace_invitations  -->  workspaces : workspace_id → id
workspace_memberships  -->  users : user_id → id
workspace_memberships  -->  workspaces : workspace_id → id
workspaces  -->  users : archived_by → id
workspaces  -->  users : personal_user_id → id

```
