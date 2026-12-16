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
                    Err(TaskErr::Raw("bad".to_string()))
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
    assert_eq!(
        r.outcomes[3].result,
        Err(TaskErr::Raw("tác vụ bị huỷ".to_string()))
    );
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
        assert_eq!(o.result, Err(TaskErr::Raw("tác vụ bị huỷ".to_string())));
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

#[test]
fn steal_pool_phan_tan_va_dong_sach() {
    use crate::worker::steal::StealPool;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    let p = Arc::new(StealPool::<usize>::new(4));
    let mut items = Vec::new();
    for i in 0..16 {
        items.push(i);
    }
    p.push_many_balanced(items);
    let got = Arc::new(AtomicUsize::new(0));
    let mut th = Vec::new();
    for wi in 0..4 {
        let p = Arc::clone(&p);
        let got = Arc::clone(&got);
        th.push(std::thread::spawn(move || {
            let mut local = 0usize;
            while let Some(v) = p.pop_or_steal(wi) {
                if v == 0 {
                    std::thread::sleep(std::time::Duration::from_millis(40));
                } else {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                local += 1;
                got.fetch_add(1, Ordering::Relaxed);
            }
            local
        }));
    }
    std::thread::sleep(std::time::Duration::from_millis(200));
    p.close();
    let mut sum = 0usize;
    let mut active = 0usize;
    for t in th {
        let n = t.join().unwrap();
        if n > 0 {
            active += 1;
        }
        sum += n;
    }
    assert_eq!(sum, 16);
    assert!(active >= 2, "cần >=2 worker tham gia, got {active}");
}

#[test]
fn steal_pool_that_qua_worker_pool_w4() {
    // 1 task chậm 40ms + 15 task nhẹ 5ms qua spawn_shared_batch => >=2 ThreadId khác nhau.
    let mut pool = WorkerPool::new(4, HashMap::new()).expect("pool");
    let mut jobs: Vec<(Arc<SendValue>, _)> = Vec::new();
    for i in 0..16u64 {
        let p = Arc::new(SendValue::Int(i as i64));
        let f = move |_ctx: &mut WorkerCtx, v: &SendValue| -> Result<SendValue, TaskErr> {
            let n = match v {
                SendValue::Int(n) => *n,
                _ => 0,
            };
            if n == 0 {
                std::thread::sleep(std::time::Duration::from_millis(40));
            } else {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            let tid = format!("{:?}", std::thread::current().id());
            // mã hoá thread id đơn giản: hash vào int
            let mut h: i64 = 0;
            for b in tid.bytes() {
                h = h.wrapping_mul(131).wrapping_add(b as i64);
            }
            Ok(SendValue::Int(h))
        };
        jobs.push((p, f));
    }
    let handles = pool.spawn_shared_batch(jobs, false).expect("spawn");
    assert_eq!(handles.len(), 16);
    let r = pool.join().expect("join");
    assert_eq!(r.outcomes.len(), 16);
    let mut tids = std::collections::BTreeSet::new();
    for o in &r.outcomes {
        match &o.result {
            Ok(SendValue::Int(h)) => {
                tids.insert(*h);
            }
            other => panic!("kết quả sai: {:?}", other),
        }
    }
    assert!(
        tids.len() >= 2,
        "cần >=2 ThreadId khác nhau, got {} ({:?})",
        tids.len(),
        tids
    );
}
