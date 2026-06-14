use sha2::{Sha256, Digest};

use crate::masker::rules::MaskRule;

pub struct HashMaskRule {
    fields: Vec<String>,
    algorithm: String,
    salt: Option<String>,
    prefix: Option<String>,
}

impl HashMaskRule {
    pub fn new(
        fields: Vec<String>,
        algorithm: String,
        salt: Option<String>,
        prefix: Option<String>,
    ) -> Self {
        Self {
            fields,
            algorithm,
            salt,
            prefix,
        }
    }

    fn hash_sha256(&self, value: &str) -> String {
        let mut hasher = Sha256::new();
        if let Some(salt) = &self.salt {
            hasher.update(salt.as_bytes());
        }
        hasher.update(value.as_bytes());
        let result = hasher.finalize();
        let hex = hex::encode(result);
        if let Some(prefix) = &self.prefix {
            format!("{}{}", prefix, hex)
        } else {
            hex
        }
    }

    fn hash_md5(&self, value: &str) -> String {
        let mut ctx = md5_context();
        if let Some(salt) = &self.salt {
            update_md5(&mut ctx, salt.as_bytes());
        }
        update_md5(&mut ctx, value.as_bytes());
        let result = finalize_md5(ctx);
        let hex = hex::encode(result);
        if let Some(prefix) = &self.prefix {
            format!("{}{}", prefix, hex)
        } else {
            hex
        }
    }
}

impl MaskRule for HashMaskRule {
    fn name(&self) -> &str {
        "hash"
    }

    fn fields(&self) -> &[String] {
        &self.fields
    }

    fn mask_value(&self, value: &str) -> String {
        match self.algorithm.to_lowercase().as_str() {
            "md5" => self.hash_md5(value),
            _ => self.hash_sha256(value),
        }
    }
}

struct Md5Context {
    state: [u32; 4],
    count: u64,
    buffer: [u8; 64],
}

fn md5_context() -> Md5Context {
    Md5Context {
        state: [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476],
        count: 0,
        buffer: [0; 64],
    }
}

fn update_md5(ctx: &mut Md5Context, input: &[u8]) {
    let input_len = input.len();
    let mut index = (ctx.count as usize >> 3) & 0x3F;
    ctx.count = ctx.count.wrapping_add((input_len as u64) << 3);

    let part_len = 64 - index;
    let mut i = 0;

    if input_len >= part_len {
        ctx.buffer[index..].copy_from_slice(&input[..part_len]);
        transform_md5(&mut ctx.state, &ctx.buffer);

        i = part_len;
        while i + 63 < input_len {
            let mut block = [0u8; 64];
            block.copy_from_slice(&input[i..i + 64]);
            transform_md5(&mut ctx.state, &block);
            i += 64;
        }
        index = 0;
    }

    if i < input_len {
        let remaining = input_len - i;
        ctx.buffer[index..index + remaining].copy_from_slice(&input[i..]);
    }
}

fn finalize_md5(mut ctx: Md5Context) -> [u8; 16] {
    let bits = ctx.count.to_le_bytes();
    let index = (ctx.count as usize >> 3) & 0x3F;
    let pad_len = if index < 56 { 56 - index } else { 120 - index };

    let padding = [0x80u8; 64];
    update_md5(&mut ctx, &padding[..pad_len]);
    update_md5(&mut ctx, &bits);

    let mut digest = [0u8; 16];
    for i in 0..4 {
        digest[i * 4..i * 4 + 4].copy_from_slice(&ctx.state[i].to_le_bytes());
    }
    digest
}

fn transform_md5(state: &mut [u32; 4], block: &[u8; 64]) {
    let s: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22,
        5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20,
        4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23,
        6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];

    let k: [u32; 64] = [
        0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee,
        0xf57c0faf, 0x4787c62a, 0xa8304613, 0xfd469501,
        0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be,
        0x6b901122, 0xfd987193, 0xa679438e, 0x49b40821,
        0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa,
        0xd62f105d, 0x02441453, 0xd8a1e681, 0xe7d3fbc8,
        0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed,
        0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a,
        0xfffa3942, 0x8771f681, 0x6d9d6122, 0xfde5380c,
        0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70,
        0x289b7ec6, 0xeaa127fa, 0xd4ef3085, 0x04881d05,
        0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665,
        0xf4292244, 0x432aff97, 0xab9423a7, 0xfc93a039,
        0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
        0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1,
        0xf7537e82, 0xbd3af235, 0x2ad7d2bb, 0xeb86d391,
    ];

    let mut a = state[0];
    let mut b = state[1];
    let mut c = state[2];
    let mut d = state[3];

    let mut m = [0u32; 16];
    for i in 0..16 {
        m[i] = u32::from_le_bytes([
            block[i * 4],
            block[i * 4 + 1],
            block[i * 4 + 2],
            block[i * 4 + 3],
        ]);
    }

    for i in 0..64 {
        let (f, g): (u32, usize) = if i < 16 {
            ((b & c) | ((!b) & d), i)
        } else if i < 32 {
            ((d & b) | ((!d) & c), (5 * i + 1) % 16)
        } else if i < 48 {
            (b ^ c ^ d, (3 * i + 5) % 16)
        } else {
            (c ^ (b | (!d)), (7 * i) % 16)
        };

        let temp = d;
        d = c;
        c = b;
        b = b.wrapping_add(
            (a.wrapping_add(f).wrapping_add(k[i]).wrapping_add(m[g])).rotate_left(s[i]),
        );
        a = temp;
    }

    state[0] = state[0].wrapping_add(a);
    state[1] = state[1].wrapping_add(b);
    state[2] = state[2].wrapping_add(c);
    state[3] = state[3].wrapping_add(d);
}
