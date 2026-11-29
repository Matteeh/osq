# Spec Delta: stocking

## Purpose

Stocking gadgets.

## ADDED Requirements

### Requirement: Stock
The system SHALL stock every gadget.

#### Scenario: Stocks
- **WHEN** a gadget is stocked
- **THEN** its stock is set

### Requirement: Code ownership
<!-- source: src/stocking/**, tests/stocking*.test.ts, fixture/stocking/** -->
The stocking capability SHALL own `src/stocking/**`, `tests/stocking*.test.ts`, and `fixture/stocking/**`.

#### Scenario: Codebase ownership boundaries
- **WHEN** file ownership is resolved for stocking
- **THEN** system maps `src/stocking/**`, `tests/stocking*.test.ts`, and `fixture/stocking/**` to stocking
