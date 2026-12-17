# The donations file

|               |                                                           |
|---------------|-----------------------------------------------------------|
| **Status**    | Draft 0.1, a first pass, 2026-12-17. Proposed, not agreed |
| **Builds on** | `design/kinesmith-spec.md` §9                             |
| **Version**   | none yet                                                  |

`donations.toml`, at the repository root. The one source of the addresses donations go to, and of the donors.

```toml
[addresses]
btc = "..."
usdt = "..."
usdc = "..."
xmr = "..."

[donors]
ana = { name = "Ana", email = "ana@example.com", value = 100 }
```

## 1 `[addresses]`

| Field  | Type   | Meaning                       |
|--------|--------|-------------------------------|
| `btc`  | string | The address for BTC donations  |
| `usdt` | string | The address for USDT donations |
| `usdc` | string | The address for USDC donations |
| `xmr`  | string | The address for XMR donations  |

## 2 `[donors]`

One entry per donor, `<id> = { name, email, value }`, keyed by an id of the developer's choosing.

| Field   | Type   | Meaning                                    |
|---------|--------|--------------------------------------------|
| `name`  | string | The name shown in the donor hall of fame   |
| `email` | string | How to reach the donor. Never published    |
| `value` | number | The donation's value in US dollars. Not shown |
