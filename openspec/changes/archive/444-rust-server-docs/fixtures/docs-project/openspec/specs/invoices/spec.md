# invoices Specification

## Purpose
Issues invoices for accepted quotes.

## Requirements
### Requirement: Invoice numbers
Each invoice gets a number. The system SHALL number invoices without gaps. Numbers never repeat.

#### Scenario: Numbers are gapless
- **WHEN** invoices are issued
- **THEN** the numbers have no gaps

### Requirement: Code ownership
<!-- source: src/invoices/** -->
The invoices capability SHALL own its files.

#### Scenario: Invoice ownership
- **WHEN** file ownership is resolved for invoice files
- **THEN** system maps `src/invoices/**` to invoices
