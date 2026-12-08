/// Bytes in every encrypted chunk but the last: 1 MiB of content and a 16-byte tag.
pub const ENCRYPTED_CHUNK_SIZE: u64 = 1024 * 1024 + 16;

/// Most parts that S3 allows in a multipart upload.
pub const MAX_PARTS: u64 = 10_000;

/// S3 rejects parts under 5 MiB, except the last. Eight chunks keep the request count low.
const MIN_CHUNKS_PER_PART: u64 = 8;

/// Returns the part size for an upload: whole chunks, and at most [`MAX_PARTS`] parts.
#[must_use]
pub fn part_size(size: u64) -> u64 {
    let chunks = size.div_ceil(ENCRYPTED_CHUNK_SIZE);

    chunks.div_ceil(MAX_PARTS).max(MIN_CHUNKS_PER_PART) * ENCRYPTED_CHUNK_SIZE
}

/// Returns how many parts an upload has.
#[must_use]
pub fn part_count(size: u64) -> u64 {
    size.div_ceil(part_size(size))
}

/// Returns the exact length of a part counted from 1, or `None` when the upload has no such part.
#[must_use]
pub fn part_length(size: u64, number: u32) -> Option<u64> {
    let offset = u64::from(number).checked_sub(1)?.checked_mul(part_size(size))?;

    size.checked_sub(offset)
        .filter(|&left| left > 0)
        .map(|left| left.min(part_size(size)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_cover_the_upload_exactly_within_s3_limits() {
        const TIB: u64 = 1 << 40;
        let part = MIN_CHUNKS_PER_PART * ENCRYPTED_CHUNK_SIZE;

        for size in [16, part - 1, part, part + 1, 100 << 30, 4 * TIB] {
            let count = u32::try_from(part_count(size)).unwrap();
            let total: u64 = (1..=count).map(|number| part_length(size, number).unwrap()).sum();

            assert_eq!(total, size);
            assert!(u64::from(count) <= MAX_PARTS, "{count} parts for {size} bytes");
            assert_eq!(part_length(size, 0), None);
            assert_eq!(part_length(size, count + 1), None);
        }
    }
}
