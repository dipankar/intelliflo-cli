# API Coverage

This page maps the Intelliflo Platform API endpoints that the CLI currently wraps to their CLI command equivalents. It does not cover the whole Intelliflo API; endpoints not listed here are not implemented.

## Coverage Summary

| Category | Endpoints wrapped | CLI Commands |
|----------|-----------|--------------|
| Clients | 20+ | `clients *` |
| Leads | 6 | `leads *` |
| Advisers | 3 | `advisers *` |
| Plans | 15+ | `plans *` |
| Assets | 5 | `assets *` |
| Funds | 6 | `funds *` |
| Opportunities | 10 | `opportunities *` |
| Service Cases | 4 | `servicecases *` |
| Quotes | 6 | `quotes *` |
| Documents | 4 | `documents *` |
| Fees | 7 | `fees *` |
| Webhooks | 4 | `webhooks *` |
| Tenants | 2 | `tenants *` |

## Clients

| Endpoint | Method | CLI Command |
|----------|--------|-------------|
| `/clients` | GET | `intelliflo clients list` |
| `/clients/{id}` | GET | `intelliflo clients get {id}` |
| `/clients/{id}` | HEAD | `intelliflo clients exists {id}` |
| `/clients` | POST | `intelliflo clients create` |
| `/clients/{id}` | PUT | `intelliflo clients update {id}` |
| `/clients/{id}` | PATCH | `intelliflo clients update {id} --patch` |
| `/clients/{id}` | DELETE | `intelliflo clients delete {id}` |
| `/clients/segments` | GET | `intelliflo clients segments` |

### Client Sub-Resources

| Endpoint | Method | CLI Command |
|----------|--------|-------------|
| `/clients/{id}/addresses` | GET | `intelliflo clients addresses list {id}` |
| `/clients/{id}/addresses/{addressId}` | GET | `intelliflo clients addresses get {id} {addressId}` |
| `/clients/{id}/addresses` | POST | `intelliflo clients addresses create {id}` |
| `/clients/{id}/addresses/{addressId}` | PUT | `intelliflo clients addresses update {id} {addressId}` |
| `/clients/{id}/addresses/{addressId}` | DELETE | `intelliflo clients addresses delete {id} {addressId}` |

Similar patterns apply for:

- `contacts`
- `dependants`
- `employments`
- `incomes`
- `expenditures`
- `vulnerabilities`
- `marketing-preferences`
- `relationships`

## Leads

| Endpoint | Method | CLI Command |
|----------|--------|-------------|
| `/leads` | GET | `intelliflo leads list` |
| `/leads/{id}` | GET | `intelliflo leads get {id}` |
| `/leads/{id}` | HEAD | `intelliflo leads exists {id}` |
| `/leads` | POST | `intelliflo leads create` |
| `/leads/{id}` | PUT | `intelliflo leads update {id}` |
| `/leads/{id}` | DELETE | `intelliflo leads delete {id}` |
| `/leads/{id}/opportunities` | GET | `intelliflo leads opportunities {id}` |

## Advisers

| Endpoint | Method | CLI Command |
|----------|--------|-------------|
| `/advisers` | GET | `intelliflo advisers list` |
| `/advisers/{id}` | GET | `intelliflo advisers get {id}` |
| `/advisers/{id}` | HEAD | `intelliflo advisers exists {id}` |

## Plans

| Endpoint | Method | CLI Command |
|----------|--------|-------------|
| `/clients/{clientId}/plans` | GET | `intelliflo plans list {clientId}` |
| `/clients/{clientId}/plans/{planId}` | GET | `intelliflo plans get {clientId} {planId}` |
| `/clients/{clientId}/plans/{planId}` | HEAD | `intelliflo plans exists {clientId} {planId}` |
| `/clients/{clientId}/plans` | POST | `intelliflo plans create {clientId}` |
| `/clients/{clientId}/plans/{planId}` | PUT | `intelliflo plans update {clientId} {planId}` |
| `/clients/{clientId}/plans/{planId}` | PATCH | `intelliflo plans update {clientId} {planId} --patch` |
| `/clients/{clientId}/plans/{planId}` | DELETE | `intelliflo plans delete {clientId} {planId}` |

### Plan Sub-Resources

| Endpoint | Method | CLI Command |
|----------|--------|-------------|
| `/clients/{clientId}/plans/{planId}/holdings` | GET | `intelliflo plans holdings {clientId} {planId}` |
| `/clients/{clientId}/plans/{planId}/contributions` | GET | `intelliflo plans contributions {clientId} {planId}` |
| `/clients/{clientId}/plans/{planId}/withdrawals` | GET | `intelliflo plans withdrawals {clientId} {planId}` |
| `/clients/{clientId}/plans/{planId}/valuations` | GET | `intelliflo plans valuations {clientId} {planId}` |
| `/clients/{clientId}/plans/{planId}/beneficiaries` | GET | `intelliflo plans beneficiaries {clientId} {planId}` |
| `/clients/{clientId}/plans/{planId}/charges` | GET | `intelliflo plans charges {clientId} {planId}` |
| `/clients/{clientId}/plans/{planId}/transactions` | GET | `intelliflo plans transactions {clientId} {planId}` |
| `/clients/{clientId}/plans/{planId}/fees` | GET | `intelliflo plans fees {clientId} {planId}` |

## Assets

| Endpoint | Method | CLI Command |
|----------|--------|-------------|
| `/clients/{clientId}/assets` | GET | `intelliflo assets list {clientId}` |
| `/clients/{clientId}/assets/{assetId}` | GET | `intelliflo assets get {clientId} {assetId}` |
| `/clients/{clientId}/assets` | POST | `intelliflo assets create {clientId}` |
| `/clients/{clientId}/assets/{assetId}` | PUT | `intelliflo assets update {clientId} {assetId}` |
| `/clients/{clientId}/assets/{assetId}` | DELETE | `intelliflo assets delete {clientId} {assetId}` |
| `/clients/{clientId}/assets/{assetId}/valuations` | GET | `intelliflo assets valuations {clientId} {assetId}` |

## Funds

| Endpoint | Method | CLI Command |
|----------|--------|-------------|
| `/funds` | GET | `intelliflo funds list` |
| `/funds/{id}` | GET | `intelliflo funds get {id}` |
| `/funds` | POST | `intelliflo funds create` |
| `/funds/{id}` | PUT | `intelliflo funds update {id}` |
| `/funds/sectors` | GET | `intelliflo funds sectors` |
| `/funds/providers` | GET | `intelliflo funds providers` |
| `/product-providers` | GET | `intelliflo funds product-providers` |

## Opportunities

| Endpoint | Method | CLI Command |
|----------|--------|-------------|
| `/clients/{clientId}/opportunities` | GET | `intelliflo opportunities list-client {clientId}` |
| `/leads/{leadId}/opportunities` | GET | `intelliflo opportunities list-lead {leadId}` |
| `/clients/{clientId}/opportunities/{id}` | GET | `intelliflo opportunities get-client {clientId} {id}` |
| `/clients/{clientId}/opportunities` | POST | `intelliflo opportunities create-client {clientId}` |
| `/opportunities/types` | GET | `intelliflo opportunities types` |
| `/opportunities/statuses` | GET | `intelliflo opportunities statuses` |
| `/campaigns` | GET | `intelliflo opportunities campaigns` |
| `/campaigns/types` | GET | `intelliflo opportunities campaign-types` |
| `/campaigns/channels` | GET | `intelliflo opportunities campaign-channels` |
| `/propositions` | GET | `intelliflo opportunities propositions` |

## Service Cases

| Endpoint | Method | CLI Command |
|----------|--------|-------------|
| `/clients/{clientId}/servicecases` | GET | `intelliflo servicecases list {clientId}` |
| `/clients/{clientId}/servicecases/{caseId}` | GET | `intelliflo servicecases get {clientId} {caseId}` |
| `/clients/{clientId}/servicecases` | POST | `intelliflo servicecases create {clientId}` |
| `/clients/{clientId}/servicecases/{caseId}` | PUT | `intelliflo servicecases update {clientId} {caseId}` |

## Quotes

| Endpoint | Method | CLI Command |
|----------|--------|-------------|
| `/clients/{clientId}/quotes` | GET | `intelliflo quotes list {clientId}` |
| `/clients/{clientId}/quotes/{quoteId}` | GET | `intelliflo quotes get {clientId} {quoteId}` |
| `/clients/{clientId}/quotes` | POST | `intelliflo quotes create {clientId}` |
| `/clients/{clientId}/quotes/{quoteId}/status` | PUT | `intelliflo quotes set-status {clientId} {quoteId} {status}` |
| `/clients/{clientId}/quotes/{quoteId}/results` | GET | `intelliflo quotes results {clientId} {quoteId}` |
| `/clients/{clientId}/quotes/{quoteId}/results/{resultId}/benefits` | GET | `intelliflo quotes benefits {clientId} {quoteId} {resultId}` |

## Documents

| Endpoint | Method | CLI Command |
|----------|--------|-------------|
| `/clients/{clientId}/documents` | GET | `intelliflo documents list {clientId}` |
| `/clients/{clientId}/documents/{documentId}` | GET | `intelliflo documents get {clientId} {documentId}` |
| `/clients/{clientId}/documents/{documentId}` | PUT | `intelliflo documents update {clientId} {documentId}` |
| `/documents/folders` | GET | `intelliflo documents folders` |

## Fees

| Endpoint | Method | CLI Command |
|----------|--------|-------------|
| `/clients/{clientId}/fees` | GET | `intelliflo fees list-client {clientId}` |
| `/clients/{clientId}/fees/{feeId}` | GET | `intelliflo fees get-client {clientId} {feeId}` |
| `/clients/{clientId}/fees` | POST | `intelliflo fees create-client {clientId}` |
| `/clients/{clientId}/fees/{feeId}` | PUT | `intelliflo fees update-client {clientId} {feeId}` |
| `/clients/{clientId}/plans/{planId}/fees` | GET | `intelliflo fees list-plan {clientId} {planId}` |
| `/clients/{clientId}/plans/{planId}/fees/{feeId}` | POST | `intelliflo fees link-plan {clientId} {planId} {feeId}` |
| `/clients/{clientId}/plans/{planId}/fees/{feeId}` | DELETE | `intelliflo fees unlink-plan {clientId} {planId} {feeId}` |

## Webhooks

| Endpoint | Method | CLI Command |
|----------|--------|-------------|
| `/webhooks` | GET | `intelliflo webhooks list` |
| `/webhooks/{id}` | GET | `intelliflo webhooks get {id}` |
| `/webhooks` | POST | `intelliflo webhooks create` |
| `/webhooks/{id}` | DELETE | `intelliflo webhooks delete {id}` |

## Tenants

| Endpoint | Method | CLI Command |
|----------|--------|-------------|
| `/tenants/current` | GET | `intelliflo tenants current` |
| `/tenants/{id}` | GET | `intelliflo tenants get {id}` |

## Query Parameters

The CLI maps these OData query parameters:

| API Parameter | CLI Option |
|---------------|------------|
| `$filter` | `--filter` |
| `$top` | `--top` |
| `$skip` | `--skip` |
| `$orderby` | `--order-by` |

## Request Body

For POST and PUT requests, the CLI accepts body data via:

| CLI Option | Description |
|------------|-------------|
| `--data` | Inline JSON |
| `--file` | Path to JSON file |
| `--stdin` | Read from stdin |
