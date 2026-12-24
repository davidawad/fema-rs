# fema-rs

Read OpenFEMA disaster, flood-insurance and grant data, and FEMA's public map layers, from Rust with no API key.

![A flood-insurance claim decoded from an invented response](docs/showcase/showcase.png)

*Real output on invented sample data; more in [docs/showcase.md](docs/showcase.md).*

`fema-rs` provides blocking access to OpenFEMA and FEMA ArcGIS JSON endpoints.

## Install

```toml
[dependencies]
fema = { git = "https://github.com/davidawad/fema-rs", tag = "v0.1.0" }
```

## Usage

```rust
use fema::Client;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let response = Client::new().get_json(
        "https://www.fema.gov/api/open/v3/NfipClaims?$top=1",
    )?;
    println!("{}", response);
    Ok(())
}
```

`Client::with_cache_dir` opts into caller-owned content-addressed response caching. `offline(true)` requires a cache hit. The client retries transient transport failures and HTTP 429/5xx responses. It covers OpenFEMA JSON collections and public FEMA-hosted ArcGIS REST JSON.

Requests go through `HTTP_PROXY` or `HTTPS_PROXY` when those are set. FEMA refuses some cloud networks with HTTP 403.

## Terms

| Source | Automated access | Redistribution and attribution | Rate limits |
|---|---|---|---|
| [OpenFEMA](https://www.fema.gov/about/openfema/data-sets) | Public REST API; requests should be paginated. | Federal data is generally public domain; retain FEMA source attribution. | No numeric limit stated in the dataset portal. |
| [FEMA National Risk Index](https://hazards.fema.gov/nri/data-resources) | Public ArcGIS query services. | Public federal data; credit FEMA. | No numeric limit stated. |

Responses are not copied into fixtures; tests use synthesized values.

## Related crates

No crate on crates.io covers OpenFEMA. Checked on crates.io 2026-12-24.

## License

GPL-3.0-or-later; see [LICENSE](LICENSE). Unofficial client, not affiliated with or endorsed by FEMA.
