//! The subscriber read paths must retain their dedicated B-tree indexes on a migrated database.
use laravel::{db, testing::prelude::*};

#[laravel::test]
async fn global_suppression_has_a_dedicated_email_index(_app: Application) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        let email = tx
            .query("SELECT pg_get_indexdef(i.indexrelid,1,true) AS first_key FROM pg_index i JOIN pg_class c ON c.oid=i.indexrelid JOIN pg_am a ON a.oid=c.relam WHERE i.indexrelid=to_regclass('newsletter_subscribers_email_idx') AND i.indrelid='newsletter_subscribers'::regclass AND i.indisvalid AND i.indisready AND NOT i.indisunique AND i.indnkeyatts=1 AND i.indpred IS NULL AND a.amname='btree'")
            .select_one()
            .await?
            .expect("a valid nonunique global email index");
        assert_eq!(email.try_get::<String>("first_key")?, "email");
        Ok(())
    }).await
}

#[laravel::test]
async fn referral_counts_have_a_publication_referrer_index_without_status_write_amplification(
    _app: Application,
) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        let referrals = tx
            .query("SELECT pg_get_indexdef(i.indexrelid,1,true) AS first_key,pg_get_indexdef(i.indexrelid,2,true) AS second_key,pg_get_expr(i.indpred,i.indrelid) AS predicate FROM pg_index i JOIN pg_class c ON c.oid=i.indexrelid JOIN pg_am a ON a.oid=c.relam WHERE i.indexrelid=to_regclass('newsletter_subscribers_referrer_idx') AND i.indrelid='newsletter_subscribers'::regclass AND i.indisvalid AND i.indisready AND NOT i.indisunique AND i.indnkeyatts=2 AND a.amname='btree'")
            .select_one()
            .await?
            .expect("a valid nonunique publication/referrer index");
        assert_eq!(referrals.try_get::<String>("first_key")?, "publication_id");
        assert_eq!(referrals.try_get::<String>("second_key")?, "referred_by");
        assert_eq!(referrals.try_get::<String>("predicate")?, "(referred_by IS NOT NULL)");
        Ok(())
    }).await
}
