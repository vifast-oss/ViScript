// SPDX-License-Identifier: MIT OR Apache-2.0
use super::*;
use std::collections::HashMap;
use std::sync::Arc;

#[test]
fn fast_slot_order() {
    let mut pool = WorkerPool::new(4, HashMap::new()).expect("pool");
    let jobs: Vec<(Arc<SendValue>, _)> = (0..100)
        .map(|i| {
            let p = Arc::new(SendValue::Int(i as i64));
            let f = move |v: &SendValue| {
                if let SendValue::Int(n) = v {
                    Ok(SendValue::Int(n + 1))
                } else {
                    Err("bad".to_string())
                }
            };
            (p, f)
        })
        .collect();
    let handles = pool.spawn_cpu_batch(jobs, false).expect("spawn");
    assert_eq!(handles.len(), 100);
    let r = pool.join().expect("join");
    assert_eq!(r.outcomes.len(), 100);
    for (i, o) in r.outcomes.iter().enumerate() {
        assert_eq!(o.result, Ok(SendValue::Int(i as i64 + 1)));
    }
}

#[test]
fn fast_cancel() {
    let mut pool = WorkerPool::new(1, HashMap::new()).expect("pool");
    let jobs: Vec<(Arc<SendValue>, _)> = (0..10)
        .map(|i| {
            let p = Arc::new(SendValue::Int(i as i64));
            let f = move |v: &SendValue| Ok(v.clone());
            (p, f)
        })
        .collect();
    let handles = pool.spawn_cpu_batch(jobs, false).expect("spawn");
    handles[3].cancel();
    let r = pool.join().expect("join");
    assert!(r.outcomes[3].cancelled);
    assert_eq!(r.outcomes[3].result, Err("tác vụ bị huỷ".to_string()));
}

#[test]
fn fast_pre_cancelled() {
    let mut pool = WorkerPool::new(4, HashMap::new()).expect("pool");
    let jobs: Vec<(Arc<SendValue>, _)> = (0..8)
        .map(|i| {
            let p = Arc::new(SendValue::Int(i as i64));
            let f = move |v: &SendValue| Ok(v.clone());
            (p, f)
        })
        .collect();
    let handles = pool.spawn_cpu_batch(jobs, true).expect("spawn");
    for h in &handles {
        assert!(h.is_cancelled());
    }
    let r = pool.join().expect("join");
    assert_eq!(r.outcomes.len(), 8);
    for o in &r.outcomes {
        assert!(o.cancelled);
        assert_eq!(o.result, Err("tác vụ bị huỷ".to_string()));
    }
}

// **VD-453**: fast tasks phải publish outcome_board/wait_board khi chạy Sequential (W=1).
#[test]
fn fast_boards_sequential_w1() {
    use std::sync::Arc;
    let mut pool = WorkerPool::new(1, HashMap::new()).expect("pool");
    let board = Arc::new(OutcomeBoard::new());
    pool.attach_outcome_board(Arc::clone(&board));
    let jobs: Vec<(Arc<SendValue>, _)> = (0..4)
        .map(|i| {
            let p = Arc::new(SendValue::Int(i as i64));
            let f = move |v: &SendValue| Ok(v.clone());
            (p, f)
        })
        .collect();
    let handles = pool.spawn_cpu_batch(jobs, false).expect("spawn");
    let ids: Vec<TaskId> = handles.iter().map(|h| h.id()).collect();
    // Sequential: worker_loop không chạy ⇒ pump trước join phải rỗng, join publish.
    let r = pool.join().expect("join");
    assert_eq!(r.outcomes.len(), 4);
    for id in &ids {
        assert!(
            board.try_take(*id).is_some(),
            "outcome phải publish ở join (Sequential)"
        );
    }
}

// **VD-453**: fast tasks publish outcome_board trong worker (Parallel, W=4) — pump có thể rút.
#[test]
fn fast_boards_parallel_w4() {
    let mut pool = WorkerPool::new(4, HashMap::new()).expect("pool");
    let board = Arc::new(OutcomeBoard::new());
    pool.attach_outcome_board(Arc::clone(&board));
    let jobs: Vec<(Arc<SendValue>, _)> = (0..8)
        .map(|i| {
            let p = Arc::new(SendValue::Int(i as i64));
            let f = move |v: &SendValue| Ok(v.clone());
            (p, f)
        })
        .collect();
    let handles = pool.spawn_cpu_batch(jobs, false).expect("spawn");
    let ids: Vec<TaskId> = handles.iter().map(|h| h.id()).collect();
    // Parallel: worker_loop publish trong lúc chạy; pump trước join phải rút được ít nhất 1.
    let mut got = 0usize;
    for _ in 0..50 {
        let outs = crate::worker::rut_outcome(&board, &ids, false);
        got += outs.len();
        if got >= 8 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    // join để dọn.
    let r = pool.join().expect("join");
    assert_eq!(r.outcomes.len(), 8);
    // Tổng pump + join phải cover đủ (first-wins ⇒ không double-count).
    assert_eq!(got, 8, "pump phải rút đủ 8 outcome trong Parallel");
}
