# Tasks

## 1. Config

- [x] 1. When osq.toml sets outputPollMs, the config kernel reads it into the timeouts, 200 milliseconds by default, and init's template lists it

## 2. Processes that outlive osq

- [x] 2. When the harnesses kernel runs a program detached, its output and exit code go to files, and a later caller can follow the recorded program from those files
- [x] 3. When the run feature runs a verify, the harnesses kernel records its process beside the run lock while it runs
- [x] 4. When the run feature starts a task, the task request carries the output stem and the adopt flag to every start
- [x] 5. When a start request names output files, the pi harness runs pi detached, and with adopt it follows the recorded pi instead of starting one

## 3. Adoption in the loop

- [x] 6. When the loop kernel reaps a change, it leaves a lock whose holder is gone and whose task output exists for adoption, and stops a verify group whose run is gone
- [x] 7. When a pass finds an adoptable lock, it starts a lane that runs that task first, and writes under .run/output do not wake the loop

## 4. Adoption in the run feature

- [x] 8. When the run feature starts pi, its output goes to files under .run/output with the scope audit's before snapshot, and the files are removed when the run ends
- [x] 9. When osq run finds a lock whose process is gone and the task's output files, it takes the lock over and finishes the task from the files

## 5. ADR checks

- [x] 10. When osq reads ADR 032, section 3 names the poll and the rerun verify, its checks name the detached process, follow and adoption tests, and adoption leaves its open list
