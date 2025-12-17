# Distributed Computer - API Specification

**Version**: 1.0.0
**Last Updated**: 2025-12-17
**Status**: Draft

---

## Overview

The Distributed Computer exposes two API interfaces:
1. **JSON-RPC** (port 9944) - Request/response for queries and submissions
2. **WebSocket** (port 9945) - Real-time subscriptions and events

---

## JSON-RPC API

### Endpoint
```
http://localhost:9944
```

### Request Format
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "method_name",
  "params": {}
}
```

### Response Format
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {}
}
```

---

## Methods

### System Methods

#### `system_health`
Returns node health status.

**Parameters**: None

**Returns**:
```json
{
  "peers": 42,
  "isSyncing": false,
  "shouldHavePeers": true
}
```

---

#### `system_version`
Returns node version information.

**Parameters**: None

**Returns**:
```json
{
  "name": "dc-node",
  "version": "0.1.0",
  "chain": "distributed-computer"
}
```

---

#### `system_peers`
Returns connected peer information.

**Parameters**: None

**Returns**:
```json
{
  "peers": [
    {
      "peerId": "12D3KooW...",
      "address": "/ip4/1.2.3.4/tcp/30333",
      "capabilities": {
        "tier": "Desktop",
        "cpu_cores": 8,
        "ram_gb": 16.0
      }
    }
  ]
}
```

---

### Contribution Methods

#### `contribution_submit`
Submit a new contribution for validation.

**Parameters**:
```json
{
  "category": "TechnicalWork",
  "type": {
    "Code": {
      "lines_added": 150,
      "lines_removed": 30,
      "complexity": "Medium"
    }
  },
  "reference": "github:databayt/hogwarts/pull/123",
  "metrics": {
    "effort_hours": 4.0,
    "has_tests": true,
    "has_docs": true
  }
}
```

**Returns**:
```json
{
  "id": "0x1234...",
  "status": "pending",
  "estimated_points": 450
}
```

---

#### `contribution_get`
Get contribution by ID.

**Parameters**:
```json
{
  "id": "0x1234..."
}
```

**Returns**:
```json
{
  "id": "0x1234...",
  "contributor": "5GrwvaEF...",
  "category": "TechnicalWork",
  "type": { "Code": { ... } },
  "metrics": {
    "base_points": 180,
    "quality_multiplier": 2.5,
    "final_value": 450
  },
  "status": "validated",
  "validators": ["5FHne...", "5DAn..."],
  "timestamp": 1702828800
}
```

---

#### `contribution_list`
List contributions with optional filters.

**Parameters**:
```json
{
  "contributor": "5GrwvaEF...",  // optional
  "category": "TechnicalWork",   // optional
  "status": "validated",         // optional
  "limit": 50,
  "offset": 0
}
```

**Returns**:
```json
{
  "contributions": [ ... ],
  "total": 150
}
```

---

### Balance Methods

#### `balance_get`
Get account balance.

**Parameters**:
```json
{
  "address": "5GrwvaEF..."
}
```

**Returns**:
```json
{
  "address": "5GrwvaEF...",
  "balance": 12500,
  "pending": 450,
  "locked": 1000
}
```

---

#### `balance_history`
Get balance history.

**Parameters**:
```json
{
  "address": "5GrwvaEF...",
  "from_block": 1000,
  "to_block": 2000
}
```

**Returns**:
```json
{
  "history": [
    {
      "block": 1500,
      "change": 450,
      "reason": "contribution_reward",
      "reference": "0x1234..."
    }
  ]
}
```

---

### Block Methods

#### `block_get`
Get block by number or hash.

**Parameters**:
```json
{
  "number": 12345
}
// or
{
  "hash": "0xabcd..."
}
```

**Returns**:
```json
{
  "header": {
    "number": 12345,
    "parent_hash": "0x...",
    "state_root": "0x...",
    "timestamp": 1702828800,
    "validator": "5GrwvaEF..."
  },
  "contributions": [ ... ],
  "resource_proofs": [ ... ]
}
```

---

#### `block_latest`
Get latest block.

**Parameters**: None

**Returns**: Same as `block_get`

---

### Governance Methods

#### `governance_submit_proposal`
Submit a governance proposal.

**Parameters**:
```json
{
  "title": "Update contribution formula",
  "description": "Proposal to increase test multiplier...",
  "rfc_url": "https://github.com/databayt/distributed-computer/discussions/42",
  "changes": [ ... ]
}
```

**Returns**:
```json
{
  "id": "0x5678...",
  "status": "pending",
  "voting_ends": 1705420800
}
```

---

#### `governance_vote`
Vote on a proposal.

**Parameters**:
```json
{
  "proposal_id": "0x5678...",
  "vote": "Yes",  // Yes | No | Abstain
  "comment": "I support this change because..."
}
```

**Returns**:
```json
{
  "success": true,
  "voting_power_used": 500
}
```

---

#### `governance_proposals`
List proposals.

**Parameters**:
```json
{
  "status": "active",  // active | passed | rejected | all
  "limit": 20
}
```

**Returns**:
```json
{
  "proposals": [
    {
      "id": "0x5678...",
      "title": "...",
      "votes_yes": 15000,
      "votes_no": 3000,
      "status": "active"
    }
  ]
}
```

---

## WebSocket Subscriptions

### Endpoint
```
ws://localhost:9945
```

### Subscribe Format
```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "subscribe",
  "params": {
    "subscription": "subscription_name",
    "params": {}
  }
}
```

### Unsubscribe Format
```json
{
  "jsonrpc": "2.0",
  "id": 2,
  "method": "unsubscribe",
  "params": {
    "subscription_id": "abc123"
  }
}
```

---

## Subscriptions

### `newBlocks`
Receive new blocks as they're finalized.

**Event**:
```json
{
  "subscription": "abc123",
  "result": {
    "header": { ... },
    "contributions_count": 5
  }
}
```

---

### `newContributions`
Receive new contributions as they're validated.

**Params**:
```json
{
  "contributor": "5GrwvaEF..."  // optional filter
}
```

**Event**:
```json
{
  "subscription": "abc123",
  "result": {
    "id": "0x1234...",
    "contributor": "5GrwvaEF...",
    "points": 450
  }
}
```

---

### `balanceUpdates`
Receive balance changes.

**Params**:
```json
{
  "address": "5GrwvaEF..."
}
```

**Event**:
```json
{
  "subscription": "abc123",
  "result": {
    "address": "5GrwvaEF...",
    "new_balance": 13000,
    "change": 500,
    "reason": "contribution_reward"
  }
}
```

---

### `proposalUpdates`
Receive governance proposal updates.

**Event**:
```json
{
  "subscription": "abc123",
  "result": {
    "id": "0x5678...",
    "status": "passed",
    "votes_yes": 20000,
    "votes_no": 5000
  }
}
```

---

## Error Codes

| Code | Message | Description |
|------|---------|-------------|
| -32600 | Invalid Request | JSON-RPC format error |
| -32601 | Method not found | Unknown method |
| -32602 | Invalid params | Parameter validation failed |
| -32603 | Internal error | Server error |
| 1001 | Not synced | Node is still syncing |
| 1002 | Contribution invalid | Validation failed |
| 1003 | Insufficient balance | Not enough HWC |
| 1004 | Unauthorized | Signature invalid |
| 1005 | Rate limited | Too many requests |

---

## Rate Limits

| Endpoint Type | Limit |
|---------------|-------|
| Read methods | 100 req/min |
| Write methods | 10 req/min |
| Subscriptions | 10 active |

---

## Authentication

For write operations, requests must include a signature:

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "contribution_submit",
  "params": { ... },
  "signature": {
    "signer": "5GrwvaEF...",
    "signature": "0x...",
    "nonce": 42
  }
}
```

The signature is created by signing the params with the ed25519 private key.
