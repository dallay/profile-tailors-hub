use laravel::testing::prelude::*;

/// The redirect service, configured for tests.
fn create() -> laravel::Application {
    links_redirect::configure_redirects()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("CACHE_STORE", "memory"), ("SESSION_DRIVER", "memory")])
        .create()
}

#[laravel::test(app = create)]
async fn the_redirect_endpoint_throttles_a_client(app: laravel::Application) -> laravel::Result<()> {
    for _ in 0..60 {
        let response = app.get("/some-slug").await;
        assert_ne!(
            response.status(),
            429,
            "the limit must not trigger before the allowance is spent"
        );
    }

    // The bucket refills while the client keeps hitting, so the limit shows up within a few
    // more requests.
    let mut throttled = false;
    for _ in 0..10 {
        if app.get("/some-slug").await.status() == 429 {
            throttled = true;
            break;
        }
    }
    assert!(throttled, "a client that keeps hitting must be throttled");
    Ok(())
}
