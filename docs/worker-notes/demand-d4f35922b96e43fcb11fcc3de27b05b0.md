Start: inspect ada/ state vs task, run gate, fix review findings.
Tests run: f64 replay fails 'overflow' at tests line 508; investigating.
Fixed overflow test (dln 800, exp(200) is finite in f64). All 10 AUnit tests pass; gnatprove ok. Done.
