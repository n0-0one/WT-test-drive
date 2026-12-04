//! Share codes: `WTD1-` + base64url(deflate(JSON setup)).

use crate::mission::Setup;

pub const PREFIX: &str = "WTD1-";
const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn b64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len() * 4 / 3 + 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        let chars = chunk.len() + 1;
        for i in 0..chars {
            out.push(B64[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
    }
    out
}

fn b64_decode(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0;
    for c in s.bytes() {
        let v = B64.iter().position(|&x| x == c)? as u32;
        buf = buf << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    Some(out)
}

pub fn encode(s: &Setup) -> String {
    let json = serde_json::to_vec(s).expect("setup serializes");
    format!("{PREFIX}{}", b64_encode(&miniz_oxide::deflate::compress_to_vec(&json, 9)))
}

pub fn decode(code: &str) -> Result<Setup, String> {
    let body = code.trim().strip_prefix(PREFIX).ok_or("not a WT Test Drive code (must start with WTD1-)")?;
    if body.len() > 16 * 1024 {
        return Err("code is too long".into());
    }
    let raw = b64_decode(body).ok_or("code contains invalid characters")?;
    let json = miniz_oxide::inflate::decompress_to_vec_with_limit(&raw, 256 * 1024).map_err(|_| "code is damaged")?;
    serde_json::from_slice(&json).map_err(|e| format!("code is not a valid setup: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let mut s = Setup { vehicle: "germ_pzkpfw_VI_ausf_b_tiger_IIh".into(), base: "testflight_ussr_tft".into(), ..Default::default() };
        s.ammo[1] = Some(("88mm_ger_kwk43_APCR".into(), 12));
        let code = encode(&s);
        assert!(code.starts_with(PREFIX));
        assert_eq!(decode(&code).unwrap(), s);
        assert!(decode("TD3-abc").is_err());
        assert!(decode("WTD1-!!").is_err());
        for n in 0..10usize {
            let d: Vec<u8> = (0..n as u8).collect();
            assert_eq!(b64_decode(&b64_encode(&d)).unwrap(), d);
        }
    }
}
