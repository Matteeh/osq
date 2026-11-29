# gadgets Specification

## Purpose

Gadgets are counted, priced and stocked.

## Requirements

### Requirement: Count
The system SHALL count every gadget.

#### Scenario: Counts
- **WHEN** a gadget is counted
- **THEN** the count rises

### Requirement: Code ownership
<!-- note: one owner -->
<!--   SOURCE:   src/gadgets/**,   -->
The gadgets capability SHALL own the gadgets code.

#### Scenario: Codebase ownership boundaries
- **WHEN** file ownership is resolved for gadgets
- **THEN** system maps `src/gadgets/**` to gadgets

### Requirement: Price
The system SHALL price every gadget.

#### Scenario: Prices
- **WHEN** a gadget is priced
- **THEN** its price is set

### Requirement: Stock
The system SHALL stock every gadget.

#### Scenario: Stocks
- **WHEN** a gadget is stocked
- **THEN** its stock is set
