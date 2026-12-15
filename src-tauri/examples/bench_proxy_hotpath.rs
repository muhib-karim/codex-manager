use codex_manager_lib::models::{Account, RequestContext, RoutingStrategy, UsageSnapshot};
use codex_manager_lib::proxy::{
    extract_routing_hints, extract_session_id, should_forward_response_header,
};
use codex_manager_lib::routing::RoutingEngine;
use codex_manager_lib::storage::EncryptedStore;
use serde_json::Value;
use std::collections::HashMap;
use std::hint::black_box;
use std::time::Instant;
use uuid::Uuid;

/// Baseline full-DOM JSON inspection (before optimization).
fn baseline_extract_hints(body_bytes: &[u8]) -> (String, Option<String>) {
    let json_body: Option<Value> = serde_json::from_slice(body_bytes).ok();
    let model = json_body
        .as_ref()
        .and_then(|v| v.get("model"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let session_id = json_body.as_ref().and_then(extract_session_id);
    (model, session_id)
}

/// Baseline allocating header allowlist check (before optimization).
fn baseline_should_forward_header(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower == "content-type"
        || lower == "cache-control"
        || lower == "retry-after"
        || lower == "x-request-id"
        || lower.starts_with("x-ratelimit-")
        || lower.starts_with("openai-")
}

/// Baseline two-Vec + HashMap routing resolution (before optimization).
fn baseline_route_round_robin(
    accounts: &[Account],
    last_selected: &HashMap<Uuid, u64>,
    rr_next: &mut usize,
) -> Uuid {
    #[derive(Clone, Copy)]
    struct Cand {
        id: Uuid,
        _last: u64,
    }
    let mut eligible = Vec::new();
    for acc in accounts {
        if acc.enabled {
            eligible.push(Cand {
                id: acc.id,
                _last: last_selected.get(&acc.id).copied().unwrap_or(0),
            });
        }
    }
    let mut candidates = Vec::new();
    for c in eligible {
        candidates.push(c);
    }
    let pos = *rr_next % candidates.len();
    *rr_next = rr_next.wrapping_add(1);
    candidates[pos].id
}

fn main() {
    // 1. Proxy JSON routing peek (50-turn ~95 KB chat payload)
    let messages: Vec<Value> = (0..50)
        .map(|i| {
            serde_json::json!({
                "role": if i == 0 { "system" } else if i % 2 == 1 { "user" } else { "assistant" },
                "content": format!("Turn {i}: {}", "The quick brown fox jumps over the lazy dog. ".repeat(40))
            })
        })
        .collect();
    let payload = serde_json::json!({
        "model": "gpt-4o",
        "temperature": 0.2,
        "stream": true,
        "messages": messages,
    });
    let body_bytes = serde_json::to_vec(&payload).unwrap();
    let json_iters = 2_000;

    let t0 = Instant::now();
    for _ in 0..json_iters {
        black_box(baseline_extract_hints(black_box(&body_bytes)));
    }
    let before_json_us = t0.elapsed().as_secs_f64() * 1e6 / json_iters as f64;

    let t1 = Instant::now();
    for _ in 0..json_iters {
        black_box(extract_routing_hints(black_box(&body_bytes)));
    }
    let after_json_us = t1.elapsed().as_secs_f64() * 1e6 / json_iters as f64;

    // 2. Response header filtering (20 headers x 50,000 requests)
    let headers = [
        "Content-Type",
        "Cache-Control",
        "Retry-After",
        "X-Request-Id",
        "X-RateLimit-Limit-Requests",
        "X-RateLimit-Remaining-Tokens",
        "OpenAI-Organization",
        "OpenAI-Processing-Ms",
        "Set-Cookie",
        "Transfer-Encoding",
        "Content-Length",
        "Server",
        "Date",
        "Connection",
        "CF-Ray",
        "Alt-Svc",
    ];
    let hdr_iters = 50_000;
    let t2 = Instant::now();
    let mut c_before = 0usize;
    for _ in 0..hdr_iters {
        for h in &headers {
            if baseline_should_forward_header(black_box(h)) {
                c_before += 1;
            }
        }
    }
    let before_hdr_us = t2.elapsed().as_secs_f64() * 1e6 / hdr_iters as f64;

    let t3 = Instant::now();
    let mut c_after = 0usize;
    for _ in 0..hdr_iters {
        for h in &headers {
            if should_forward_response_header(black_box(h)) {
                c_after += 1;
            }
        }
    }
    let after_hdr_us = t3.elapsed().as_secs_f64() * 1e6 / hdr_iters as f64;
    assert_eq!(c_before, c_after);

    // 3. 64-account RoundRobin & Sticky routing selection
    let accounts: Vec<Account> = (0..64)
        .map(|i| {
            Account::new(
                format!("acct-{i}"),
                format!("sk-bench-{i:04}-0123456789abcdef"),
            )
            .with_limits(Some(50.0), Some(500.0))
            .with_priority(i % 5)
        })
        .collect();
    let last_selected: HashMap<Uuid, u64> = accounts
        .iter()
        .enumerate()
        .map(|(i, a)| (a.id, i as u64))
        .collect();

    let route_iters = 100_000;
    let mut rr_cursor = 0usize;
    let t4 = Instant::now();
    for _ in 0..route_iters {
        black_box(baseline_route_round_robin(
            black_box(&accounts),
            black_box(&last_selected),
            &mut rr_cursor,
        ));
    }
    let before_rr_ns = t4.elapsed().as_secs_f64() * 1e9 / route_iters as f64;

    let engine = RoutingEngine::new(RoutingStrategy::RoundRobin);
    engine.update_accounts(accounts.clone(), HashMap::new());
    let req_ctx = RequestContext::new("gpt-4o".to_string());
    let t5 = Instant::now();
    for _ in 0..route_iters {
        let d = engine.resolve_account(black_box(&req_ctx)).unwrap();
        black_box(d.account_id);
    }
    let after_rr_ns = t5.elapsed().as_secs_f64() * 1e9 / route_iters as f64;

    let sticky_engine = RoutingEngine::new(RoutingStrategy::Sticky);
    sticky_engine.update_accounts(accounts.clone(), HashMap::new());
    let sticky_ctx =
        RequestContext::new("gpt-4o".to_string()).with_session("deadbeef01234567".to_string());
    let _ = sticky_engine.resolve_account(&sticky_ctx).unwrap();
    let t5b = Instant::now();
    for _ in 0..route_iters {
        let d = sticky_engine
            .resolve_account(black_box(&sticky_ctx))
            .unwrap();
        black_box(d.account_id);
    }
    let after_sticky_ns = t5b.elapsed().as_secs_f64() * 1e9 / route_iters as f64;

    // 4. Encrypted SQLite usage batch load (50 accounts x 10 snapshots)
    let store = EncryptedStore::open_in_memory("bench-master-key").unwrap();
    let db_accounts: Vec<Account> = (0..50)
        .map(|i| Account::new(format!("db-{i}"), format!("sk-db-{i:04}-0123456789abcdef")))
        .collect();
    for acc in &db_accounts {
        store.save_account(acc).unwrap();
        for s in 0..100 {
            let mut snap = UsageSnapshot::new(acc.id);
            snap.monthly_usage = s as f64 * 1.5;
            store.save_usage_snapshot(&snap).unwrap();
        }
    }
    let sql_iters = 200;
    let t6 = Instant::now();
    for _ in 0..sql_iters {
        let mut map = HashMap::new();
        for acc in &db_accounts {
            if let Ok(Some(u)) = store.load_latest_usage(acc.id) {
                map.insert(acc.id, u);
            }
        }
        black_box(map.len());
    }
    let before_sql_us = t6.elapsed().as_secs_f64() * 1e6 / sql_iters as f64;

    let t7 = Instant::now();
    for _ in 0..sql_iters {
        let map = store.load_all_latest_usage().unwrap();
        black_box(map.len());
    }
    let after_sql_us = t7.elapsed().as_secs_f64() * 1e6 / sql_iters as f64;

    println!("=== Codex Manager Rust Hot-Path Microbenchmarks (release) ===");
    println!(
        "proxy_json_peek ({}B / 50 msgs):       BEFORE={:.2} us | AFTER={:.2} us | speedup={:.2}x",
        body_bytes.len(),
        before_json_us,
        after_json_us,
        before_json_us / after_json_us.max(1e-6)
    );
    println!(
        "response_header_filter (16 hdrs/req):  BEFORE={:.3} us | AFTER={:.3} us | speedup={:.2}x",
        before_hdr_us,
        after_hdr_us,
        before_hdr_us / after_hdr_us.max(1e-6)
    );
    println!(
        "routing_round_robin (64 accounts):     BEFORE={:.1} ns | AFTER={:.1} ns | speedup={:.2}x",
        before_rr_ns,
        after_rr_ns,
        before_rr_ns / after_rr_ns.max(1e-6)
    );
    println!(
        "routing_sticky_hit (64 accounts):      AFTER={:.1} ns/req (O(1) direct index lookup)",
        after_sticky_ns
    );
    println!(
        "sqlite_latest_usage (50 accts x 100):   BEFORE={:.2} us | AFTER={:.2} us | speedup={:.2}x",
        before_sql_us,
        after_sql_us,
        before_sql_us / after_sql_us.max(1e-6)
    );
}
