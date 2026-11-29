# Spec Delta: costing

## Purpose

Costing gadgets.

## ADDED Requirements

### Requirement: Price
The system SHALL price every gadget.

#### Scenario: Prices
- **WHEN** a gadget is priced
- **THEN** its price is set

### Requirement: Code ownership
<!-- source: src/costing/**, tests/costing*.test.ts -->
The costing capability SHALL own `src/costing/**` and `tests/costing*.test.ts`.

#### Scenario: Codebase ownership boundaries
- **WHEN** file ownership is resolved for costing
- **THEN** system maps `src/costing/**` and `tests/costing*.test.ts` to costing
