Plan: check vendor num-core, add dep+patch, src/number.rs, lib.rs export, run gate. Notes appended per minute.
min1: read vendor (present, SNAPSHOT ok). Error has InvalidInput/Overflow, no invalid/no_result -> adapt. Next: Cargo patch, number.rs, lib.rs.
min3: wrote src/number.rs, lib.rs edits. next: cargo build offline/test
min5: fmt done; running gate
min8: dead-code fixed via typed const KEEP in number.rs (warnings gone)
min11: baseline.d number-types.txt = 2 (cfg_attr expect + rounded expect); CHANGELOG part added. running gate
