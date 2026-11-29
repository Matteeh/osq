# Spec Delta: counting

## Purpose

Counting gadgets.

## ADDED Requirements

### Requirement: Count
The system SHALL count every gadget.

#### Scenario: Counts
- **WHEN** a gadget is counted
- **THEN** the count rises

### Requirement: Code ownership
<!-- source: src/counting/** -->
The counting capability SHALL own `src/counting/**`.

#### Scenario: Codebase ownership boundaries
- **WHEN** file ownership is resolved for counting
- **THEN** system maps `src/counting/**` to counting
