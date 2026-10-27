# Tasks

## 1. Land modes and keys

- [x] 1. When a proposal names land and try, core gives the land modes and the specs kernel reads both keys

## 2. Land default

- [x] 2. When osq.toml holds a land table, the config kernel reads its default mode, and init's template lists it

## 3. Lint

- [x] 3. When a proposal's land is neither auto nor manual, or it sets try while landing auto, Rust osq lint fails with an error naming it

## 4. Show

- [x] 4. When a proposal sets land or try, Rust osq show prints the land mode and the try line after the approval line

## 5. TypeScript planner block

- [x] 5. When planners read TypeScript's planner block, it tells them to set land manual and try when a human must try a change first

## 6. Rust planner block

- [x] 6. When Rust osq init writes or doctor checks the planner block, it holds the land bullet TypeScript's block holds
