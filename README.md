# Resume Equivalence Test

Founder: D. R. Dison (https://www.linkedin.com/in/d-r-dison)

Checks that a stopped and resumed training job behaves like one that was never stopped.

A cheap cloud machine can be taken away at any moment. If the training job saved its model weights but not its optimizer memory, learning-rate schedule, random-number state, step counter or data position, it resumes differently, and nothing raises an error.

## Two checks

**Inspect** reads a checkpoint (a saved snapshot of a training job) and reports which required parts are missing. It never loads a pickle (a Python file format that can run code when loaded); it reads key names as inert data.

**Run** really does it: runs your training command once without interruption, runs it again and kills it with `SIGKILL` at a chosen step, resumes it, and compares the loss at every step.

## Quick start

```sh
cargo build --release
T=target/release/resume_equivalence_test

# What is missing from this checkpoint?
$T default_rules --framework hugging_face_trainer --output rules.json
$T inspect --checkpoint my_run/checkpoint-500 --rules rules.json

# Does a killed and resumed run match an uninterrupted one?
echo '{"schema_version":1,"tolerance":0.0001,"checkpoint_folder":"checkpoint"}' > policy.json
$T run --command "sh tests/toy_training.sh" --kill_at_step 10 --policy policy.json

# Compare two logs you already have.
$T compare --reference_log full.log --resumed_log resumed.log --tolerance 0.0001
```

Add `FORGET_OPTIMIZER=1 ` in front of `sh tests/toy_training.sh` to see the toy job forget its optimizer memory: the report says `different`, first at step 9.

## What your training command must do

* Print one line per step with the step number and loss, for example `step 12 loss 0.53`. JSON lines (`{"step":12,"loss":0.53}`), CSV with a header, or your own `line_pattern` also work.
* Save checkpoints under the folder named in the environment variable `RESUME_EQUIVALENCE_RUN_FOLDER`, and resume from there when started again (or give a `resume_command`). Each of the reference and interrupted runs gets its own fresh folder.
* `RESUME_EQUIVALENCE_PHASE` is `reference`, `interrupted` or `resumed`.

The command runs through `sh -c` with **your own permissions**. It is not sandboxed. If you stop the tool itself with Ctrl-C, check that the training command stopped too, because it runs in its own process group.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | complete or equivalent |
| 1 | a missing part or a difference |
| 2 | configuration or schema error (also a failing reference run, or a kill step never reached) |
| 3 | unreadable input |
| 4 | internal error |

## Limits you should know

* Exact equality needs deterministic arithmetic. On graphics processors, set a tolerance that fits your job.
* The reference run is not repeated, so nondeterminism and a broken resume look alike. Run with the same seed, and check your job repeats itself first.
* If several printed lines match the same step, the last one wins.
* When `run` compares the two checkpoints, a key that holds its own run folder path is read as `<run_folder>`, so remembered file paths do not count as a difference.
* The default rule sets (`hugging_face_trainer`, `pytorch_dictionary`, `pytorch_lightning`) are starting points. `pytorch_dictionary` and `pytorch_lightning` (Lightning 2.6.6) have been tried on real files; `hugging_face_trainer` has not. The Lightning set does not require random-number state, and Lightning does not save it, so a job with dropout can pass `inspect` and still be `different` under `run`. There is no rule set for Hugging Face `accelerate`. Edit them.
* Only archive-format PyTorch files were designed for; the older legacy format gets file-name rules only. The key reader was tested on streams written by Python's `pickle` and tried on a few files written by PyTorch 2.15.
* `run` needs a Unix-like system. Single-process jobs are what was tested.
* `compare` cannot tell that a job restarted from the beginning; `run` can.

## Related projects

If you write Python and PyTorch, look at these first. They were found by search on 2026-12-24 and are young: [TrainParity](https://github.com/intelland/TrainParity) and [resumecheck](https://github.com/zq9hlt0/resumecheck) test resume parity through Python adapters, and [checkpoint-surgeon](https://github.com/padmaraodinesh/checkpoint-surgeon) checks a single PyTorch file for missing resume state. This tool is narrower: a standalone command that needs no code in your training job, kills a real process in any language, and inspects whole checkpoint folders without loading them.

## Cloud storage (optional, tested against emulators only, never against real clouds)

```sh
cargo build --release --features cloud_storage
```

`inspect`, `compare` and `--output` then accept `gs://`, `s3://` and `abfss://` locations, using the standard credential variables. The default build reads local files only.

| Platform | Read | Write | Tested with |
|---|---|---|---|
| Local | yes | yes | real files |
| Amazon S3 | emulator only | emulator only | moto |
| Azure Blob | emulator only | emulator only | Azurite |
| Google Cloud Storage | emulator only | **untested** | fake-gcs-server |

The Google storage testbench could not serve these requests. Real Google writes are untested.

## Tests

`cargo test` runs 34 tests and `cargo test --all-features` runs 35, all passing on one Linux machine. In the all-features count, the emulator test only prints a skip note unless `EMULATOR_TESTS=1` is set; with it set, it passed against moto, Azurite and fake-gcs-server.

## Documents

The seven design documents are in `docs/`, the paper is in `paper/`, the JSON schemas in `schemas/`, the fixed conformance cases in `conformance/`, and the rules the repository follows in `CONSTITUTION.md`.

## License

Apache-2.0
