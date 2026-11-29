# Spec Delta: widgets

## Purpose

Gadgets are counted, priced and stocked.

## ADDED Requirements

### Requirement: Count
The system SHALL count every gadget.

#### Scenario: Counts
- **WHEN** a gadget is counted
- **THEN** the count rises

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

### Requirement: Code ownership
<!-- source: src/gadgets/** -->
The widgets capability SHALL own `src/gadgets/**`.

#### Scenario: Codebase ownership boundaries
- **WHEN** file ownership is resolved for widgets
- **THEN** system maps `src/gadgets/**` to widgets
