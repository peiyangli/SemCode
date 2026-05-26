const MAGIC: [u8; 2] = *b"SC";
const VERSION: u8 = 1;
const HEADER_LEN: usize = 10;
const CRC_LEN: usize = 8;
const CRC64_ISO_POLY: u64 = 0x0000_0000_0000_001B;
const GEOMETRIC_ICON_PATHS: [&str; 16] = [
    "M12 46 L30 12 L52 48 L40 44 L34 54 L26 42 Z M30 24 L23 38 L36 35 Z",
    "M10 32 C16 12 48 12 54 32 C50 50 20 54 10 32 Z M39 20 L50 12 L47 28 Z M25 38 L36 45 L22 48 Z",
    "M12 52 L18 16 L46 10 L54 46 L36 54 L29 36 Z M24 22 L30 30 L42 20 Z",
    "M11 24 L34 10 L54 24 L44 52 L18 48 Z M26 24 L41 28 L34 41 Z M46 16 L55 9 L53 24 Z",
    "M32 9 C45 12 54 22 55 36 C47 34 42 39 40 51 C25 55 10 46 10 31 C13 18 21 11 32 9 Z M20 23 L34 25 L23 34 Z",
    "M10 14 L48 18 L56 42 L27 54 L13 40 Z M21 23 L41 24 L34 35 L19 32 Z",
    "M14 11 L50 18 L44 52 L18 45 Z M25 19 L38 24 L31 42 Z M45 10 L56 14 L48 26 Z",
    "M11 36 C15 16 34 8 53 17 L47 51 C30 58 15 51 11 36 Z M28 18 L40 32 L23 35 Z",
    "M12 18 L35 12 L53 30 L43 54 L16 47 Z M23 25 L38 24 L35 40 L20 35 Z M47 20 L56 11 L54 27 Z",
    "M30 10 L54 24 L50 50 L24 54 L10 32 Z M29 21 L43 29 L32 43 L20 31 Z",
    "M13 14 L52 12 L46 42 L24 54 L14 36 Z M25 22 L40 19 L35 34 L22 38 Z",
    "M10 46 L21 14 L49 18 L55 43 L34 55 Z M22 43 L31 25 L43 38 Z M48 9 L56 16 L47 24 Z",
    "M16 11 L52 27 L42 54 L12 47 L24 30 Z M28 20 L42 29 L31 38 Z",
    "M11 28 L28 11 L53 22 L49 50 L21 53 Z M25 27 L37 22 L43 38 L27 42 Z",
    "M12 13 L42 10 L55 35 L37 54 L13 44 Z M24 20 L39 21 L33 35 L20 31 Z M45 18 L55 10 L52 26 Z",
    "M32 10 L52 18 L55 40 L39 54 L17 50 L10 30 Z M25 22 L42 27 L36 42 L20 36 Z",
];
const ANIMAL_ICON_PATHS: [&str; 16] = [
    "M13 40 C10 27 18 15 31 15 C42 15 52 23 53 36 C44 32 36 36 34 48 C24 50 16 47 13 40 Z M18 20 L24 8 L29 17 Z M43 19 L55 13 L51 28 Z M23 35 C27 39 34 40 39 35 C35 48 25 45 23 35 Z",
    "M11 38 C12 22 26 13 41 16 C52 19 58 30 54 43 C44 37 35 39 30 52 C20 52 12 46 11 38 Z M18 19 L25 8 L29 20 Z M43 17 L55 10 L50 25 Z M24 32 L35 35 L24 40 Z M39 25 L48 28 L39 33 Z",
    "M10 35 C11 20 25 11 39 15 C51 18 58 31 53 44 C45 38 36 40 31 53 C20 52 11 46 10 35 Z M16 21 L21 9 L28 19 Z M40 17 L54 9 L49 25 Z M18 33 C21 24 35 23 42 30 C34 33 27 37 18 33 Z",
    "M10 39 C13 25 27 16 42 19 C51 21 56 28 55 38 C47 37 39 43 38 53 C25 54 13 49 10 39 Z M19 21 L25 9 L30 21 Z M43 21 L56 15 L50 30 Z M24 36 L35 31 L42 39 L29 43 Z",
    "M12 37 C13 22 29 14 43 18 C53 22 58 33 52 44 C45 39 38 43 36 53 C24 53 14 48 12 37 Z M19 21 L24 10 L30 20 Z M43 20 L55 13 L50 29 Z M23 34 L35 26 L42 37 L29 42 Z",
    "M16 43 C13 29 21 15 36 15 C48 15 56 25 54 39 C45 34 38 39 38 52 C28 55 19 51 16 43 Z M21 19 L18 4 L30 16 Z M42 16 L54 6 L50 23 Z M24 39 C30 44 37 42 42 35 C41 50 27 53 24 39 Z",
    "M17 44 C14 28 22 15 36 15 C48 15 56 25 54 39 C46 36 40 41 39 53 C29 55 20 51 17 44 Z M20 17 L16 3 L30 16 Z M42 16 L54 6 L50 23 Z M27 32 L38 32 L33 43 Z",
    "M12 42 C11 25 24 13 39 15 C52 17 58 29 54 43 C45 39 40 45 39 55 C25 54 14 50 12 42 Z M37 15 C40 7 48 7 55 13 C48 14 44 18 43 25 Z M22 38 L35 29 L43 40 L28 46 Z",
    "M16 40 C12 28 20 17 33 16 C47 16 55 26 54 39 C45 36 39 41 37 52 C25 53 18 49 16 40 Z M14 23 L4 17 L18 17 Z M48 21 L60 16 L53 29 Z M28 37 L39 31 L45 41 L31 45 Z",
    "M12 39 C13 25 26 16 40 18 C52 20 58 31 53 43 C45 38 39 43 37 54 C25 53 14 49 12 39 Z M20 21 L17 9 L29 18 Z M41 18 L54 12 L50 28 Z M23 31 L34 27 L43 36 L30 41 Z",
    "M14 38 C16 24 30 16 43 20 C53 23 58 34 52 45 C44 40 38 44 36 54 C24 53 15 48 14 38 Z M18 24 L8 15 L23 18 Z M44 22 L56 17 L50 31 Z M25 36 L37 30 L43 41 L29 44 Z",
    "M12 40 C11 26 24 17 39 18 C51 19 58 30 54 43 C45 40 39 45 38 55 C25 54 14 49 12 40 Z M23 22 C22 11 31 8 38 15 C30 16 28 22 28 28 Z M29 37 L42 30 L47 42 L32 46 Z",
    "M13 39 C16 25 29 17 42 20 C53 23 58 34 52 45 C44 40 38 45 36 54 C24 53 15 48 13 39 Z M18 24 L7 16 L23 18 Z M42 21 L55 15 L50 31 Z M25 35 L37 30 L45 40 L30 45 Z",
    "M12 38 C13 24 28 16 42 20 C53 24 57 36 50 46 C42 41 36 45 34 55 C22 53 14 48 12 38 Z M22 22 L16 10 L30 18 Z M43 21 L55 16 L49 31 Z M24 34 L36 28 L44 39 L29 43 Z",
    "M16 41 C12 28 20 18 34 17 C48 17 56 27 54 40 C45 36 39 41 38 53 C26 54 18 49 16 41 Z M17 24 L6 18 L20 17 Z M45 20 L58 15 L51 30 Z M26 36 L38 30 L44 41 L30 45 Z",
    "M13 41 C12 27 24 17 39 18 C51 19 58 30 54 43 C45 39 39 44 38 55 C25 55 15 50 13 41 Z M19 22 L13 11 L28 18 Z M42 19 L55 13 L50 29 Z M24 35 L36 29 L44 39 L29 44 Z",
];
const CUSTOM_LINE_ICON_PATHS: [&str; 16] = [
    "M12 50 C18 34 25 20 39 10 C38 25 48 28 52 40 C45 38 38 42 34 54 M21 42 C29 39 35 34 39 27",
    "M13 45 C20 18 36 10 52 15 C46 32 35 47 15 51 M24 40 C29 34 36 30 45 27 M21 31 L31 34 M31 22 L38 29",
    "M12 36 L34 14 C43 7 57 16 50 28 L28 50 C21 57 5 45 12 36 Z M33 15 L49 31 M18 42 L25 49",
    "M36 8 L14 35 L31 35 L25 56 L52 25 L34 25 Z M22 35 L39 25",
    "M13 42 C10 25 27 15 41 18 C51 20 57 30 54 40 C48 52 28 56 17 48 M22 39 C30 42 38 38 45 31 M20 27 C25 22 32 21 38 25",
    "M12 48 L30 10 L49 48 Z M30 10 L30 55 M17 38 L43 38 M23 26 L36 26",
    "M15 46 C22 20 38 13 53 20 C47 44 31 53 13 51 M23 44 C33 40 41 32 48 22 M24 30 L36 34",
    "M16 50 L20 16 L46 12 L52 42 L34 54 Z M25 22 L40 20 L44 36 L33 45 L24 39 Z M46 12 L55 8",
    "M12 36 C18 24 31 17 46 20 L54 28 L43 33 C36 44 23 48 12 36 Z M21 35 C28 31 35 30 43 33 M46 20 L53 13",
    "M13 49 L22 17 L45 12 L53 35 L34 53 Z M23 18 L38 33 L53 35 M24 42 L34 53 M31 24 L44 21",
    "M12 51 C15 30 28 16 46 12 C45 34 34 50 14 54 M21 43 L36 28 M27 51 C31 44 37 40 45 39",
    "M16 17 L43 10 L53 33 L34 54 L13 43 Z M23 22 L39 18 L46 32 L34 44 L22 38 Z M42 10 L53 15",
    "M12 40 C21 22 35 14 52 17 L45 31 C39 45 26 53 12 52 M21 43 C29 39 36 34 43 26 M19 31 L29 34",
    "M15 50 L19 17 L38 10 L51 25 L46 45 L29 55 Z M25 22 L37 18 L45 28 L40 41 L29 47 Z M39 10 L50 12",
    "M12 30 C19 16 35 11 50 18 C46 28 39 34 29 36 L18 49 M29 36 L43 50 M22 24 C28 25 34 23 39 18",
    "M14 47 L24 15 L48 18 L54 39 L35 54 Z M25 21 L42 23 L48 37 L34 47 L23 39 Z M48 18 L56 13",
];
const FRUIT_ICON_PATHS: [&str; 16] = [
    "M31 17 C25 11 15 17 13 30 C10 47 22 56 31 49 C38 56 51 47 49 30 C47 17 37 11 31 17 Z M31 17 C30 11 34 7 40 7 M33 13 C39 10 45 11 49 16",
    "M29 12 C43 16 52 27 50 40 C48 52 36 57 25 51 C15 46 11 34 16 24 C19 17 23 13 29 12 Z M29 12 C30 8 35 7 40 10 M22 30 C27 32 32 31 37 27",
    "M18 18 C27 8 47 10 52 25 C56 40 46 54 30 53 C15 52 8 37 13 25 C14 22 16 20 18 18 Z M21 18 C22 11 29 8 36 10 M20 37 C29 43 40 39 45 30",
    "M17 14 C31 10 49 19 52 35 C54 49 40 56 27 50 C16 45 10 32 14 21 C15 18 16 16 17 14 Z M18 15 C22 9 30 8 36 12 M24 25 C30 24 37 27 42 33",
    "M16 47 C15 35 20 22 30 12 C39 22 45 35 45 47 C37 54 25 55 16 47 Z M30 12 C33 8 39 8 44 12 M23 35 C29 39 36 38 41 33",
    "M18 49 C12 38 17 24 31 12 C44 24 49 38 43 49 C35 56 26 56 18 49 Z M31 12 C31 7 36 5 42 8 M23 28 C28 32 35 32 41 28",
    "M16 42 C16 28 27 17 41 18 C51 20 57 31 53 42 C49 53 33 56 22 50 C18 48 16 45 16 42 Z M39 18 C41 11 47 9 53 13 M24 39 C31 43 41 40 47 33",
    "M20 50 C12 38 14 23 28 14 C40 6 55 12 57 26 C59 41 46 52 32 53 C27 53 23 52 20 50 Z M28 14 C30 9 36 7 42 9 M28 34 C34 39 44 37 50 30",
    "M13 42 C18 27 31 16 48 14 C48 31 41 45 28 53 C21 51 16 48 13 42 Z M48 14 C52 10 56 10 59 14 M22 42 C31 39 39 32 45 22",
    "M15 47 C20 27 33 15 51 12 C49 31 42 45 27 55 C21 54 17 51 15 47 Z M51 12 C54 8 59 9 61 13 M24 45 C34 40 42 31 48 19",
    "M17 46 C13 34 18 21 31 14 C43 18 50 30 48 43 C39 55 26 56 17 46 Z M31 14 C31 9 36 6 42 8 M25 23 C29 27 35 28 41 25 M23 41 C30 46 39 43 44 36",
    "M20 52 C12 43 13 29 23 19 C33 9 49 12 55 25 C49 42 39 51 20 52 Z M25 20 C25 13 31 10 38 11 M25 39 C33 40 43 35 50 26",
    "M12 35 C18 21 32 13 48 15 C55 25 52 39 39 48 C26 57 12 50 12 35 Z M47 15 C51 10 57 10 60 15 M22 38 C30 41 41 36 48 27",
    "M17 49 C11 36 16 22 30 14 C43 17 52 30 49 43 C44 55 27 59 17 49 Z M30 14 C31 8 37 6 43 9 M24 31 C30 35 38 34 44 29",
    "M15 44 C14 30 24 18 39 16 C51 19 57 32 52 44 C44 55 26 56 15 44 Z M39 16 C43 10 49 9 55 13 M25 28 C32 31 41 30 48 25",
    "M18 48 C12 35 18 21 32 13 C45 19 53 33 49 46 C40 55 27 56 18 48 Z M32 13 C34 8 40 7 45 10 M25 36 C31 40 40 38 46 32",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Theme {
    Animals = 0,
    Plants = 1,
    City = 2,
    Tech = 3,
    Food = 4,
    Space = 5,
    Custom = 6,
    Fruit = 7,
}

impl TryFrom<u8> for Theme {
    type Error = SemCodeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Animals),
            1 => Ok(Self::Plants),
            2 => Ok(Self::City),
            3 => Ok(Self::Tech),
            4 => Ok(Self::Food),
            5 => Ok(Self::Space),
            6 => Ok(Self::Custom),
            7 => Ok(Self::Fruit),
            _ => Err(SemCodeError::UnsupportedTheme(value)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IconRenderStyle {
    Fill,
    Stroke {
        width: &'static str,
        opacity: &'static str,
    },
}

#[derive(Debug, Clone, Copy)]
struct IconPack {
    paths: &'static [&'static str; 16],
    style: IconRenderStyle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodeOptions {
    pub theme: Theme,
    pub icon_size: u8,
}

impl Default for EncodeOptions {
    fn default() -> Self {
        Self {
            theme: Theme::Animals,
            icon_size: 64,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameInfo {
    pub theme: Theme,
    pub icon_size: u8,
    pub icon_count: u16,
    pub payload_len: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IconCode {
    pub icon_type: u8,
    pub rotation: u8,
    pub mirror: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderOptions {
    pub theme: Theme,
    pub icon_size: u32,
    pub icon_spacing: u32,
    pub columns: Option<usize>,
    pub margin: u32,
    pub show_debug_labels: bool,
    pub show_start_end: bool,
    pub background: BackgroundStyle,
    pub clip_icons: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumericOffsetOptions {
    pub theme: Theme,
    pub offset: u8,
    pub seed: u64,
    pub with_check_digit: bool,
}

impl Default for NumericOffsetOptions {
    fn default() -> Self {
        Self {
            theme: Theme::Fruit,
            offset: 3,
            seed: 0x5e6d_c0de,
            with_check_digit: true,
        }
    }
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            theme: Theme::Animals,
            icon_size: 64,
            icon_spacing: 12,
            columns: None,
            margin: 24,
            show_debug_labels: false,
            show_start_end: false,
            background: BackgroundStyle::PlainWhite,
            clip_icons: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackgroundStyle {
    Transparent,
    PlainWhite,
    TelegramGreen,
}

impl IconCode {
    pub fn new(icon_type: u8, rotation: u8, mirror: bool) -> Result<Self, SemCodeError> {
        if icon_type > 0x0f {
            return Err(SemCodeError::InvalidIconType(icon_type));
        }
        if rotation > 0x03 {
            return Err(SemCodeError::InvalidRotation(rotation));
        }

        Ok(Self {
            icon_type,
            rotation,
            mirror,
        })
    }

    pub fn from_value(value: u8) -> Result<Self, SemCodeError> {
        if value > 0x7f {
            return Err(SemCodeError::InvalidIconValue(value));
        }

        Self::new(
            (value >> 3) & 0x0f,
            (value >> 1) & 0x03,
            (value & 0x01) != 0,
        )
    }

    pub fn value(self) -> u8 {
        (self.icon_type << 3) | (self.rotation << 1) | u8::from(self.mirror)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SemCodeError {
    PayloadTooLarge(usize),
    IconCountOverflow(usize),
    TooFewIcons,
    InvalidMagic,
    UnsupportedVersion(u8),
    UnsupportedTheme(u8),
    CrcMismatch,
    InvalidIconType(u8),
    InvalidRotation(u8),
    InvalidIconValue(u8),
    InvalidNumericInput,
    InvalidNumericStart,
    InvalidNumericEnd,
    InvalidNumericChecksum,
}

pub fn encode(data: &[u8], options: EncodeOptions) -> Result<Vec<IconCode>, SemCodeError> {
    let frame = build_frame(data, options)?;
    bytes_to_icons(&frame)
}

pub fn decode(icons: &[IconCode]) -> Result<Vec<u8>, SemCodeError> {
    let bytes = icons_to_bytes(icons);
    let info = parse_header(&bytes)?;
    let total_len = HEADER_LEN + info.payload_len as usize + CRC_LEN;

    if bytes.len() < total_len {
        return Err(SemCodeError::TooFewIcons);
    }

    let payload_start = HEADER_LEN;
    let payload_end = payload_start + info.payload_len as usize;
    let crc_start = payload_end;
    let expected_crc = u64::from_be_bytes(
        bytes[crc_start..crc_start + CRC_LEN]
            .try_into()
            .expect("slice length is fixed"),
    );
    let actual_crc = crc64_iso(&bytes[..payload_end]);

    if expected_crc != actual_crc {
        return Err(SemCodeError::CrcMismatch);
    }

    Ok(bytes[payload_start..payload_end].to_vec())
}

pub fn estimate_icon_count(payload_len: usize) -> Result<usize, SemCodeError> {
    let total_bytes = HEADER_LEN
        .checked_add(payload_len)
        .and_then(|value| value.checked_add(CRC_LEN))
        .ok_or(SemCodeError::PayloadTooLarge(payload_len))?;
    Ok((total_bytes * 8).div_ceil(7))
}

pub fn frame_info_from_icons(icons: &[IconCode]) -> Result<FrameInfo, SemCodeError> {
    parse_header(&icons_to_bytes(icons))
}

pub fn encode_numeric_offset(
    digits: &str,
    options: NumericOffsetOptions,
) -> Result<Vec<IconCode>, SemCodeError> {
    if options.offset > 9 || digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err(SemCodeError::InvalidNumericInput);
    }

    let mut rng = SmallRng::new(options.seed);
    let mut icons = Vec::with_capacity(digits.len() + 3);
    icons.push(numeric_start_icon(options.offset));

    for digit in digits.bytes().map(|byte| byte - b'0') {
        icons.push(randomized_digit_icon(
            (digit + options.offset) % 10,
            &mut rng,
        ));
    }

    if options.with_check_digit {
        let check = numeric_check_digit(digits);
        icons.push(randomized_digit_icon(
            (check + options.offset) % 10,
            &mut rng,
        ));
    }

    icons.push(randomized_end_icon(&mut rng));
    Ok(icons)
}

pub fn decode_numeric_offset(
    icons: &[IconCode],
    with_check_digit: bool,
) -> Result<String, SemCodeError> {
    if icons.len() < 3 {
        return Err(SemCodeError::TooFewIcons);
    }

    let offset = numeric_offset_from_start(icons[0])?;
    if icons.last().map(|icon| icon.icon_type) != Some(15) {
        return Err(SemCodeError::InvalidNumericEnd);
    }

    let encoded_digits = &icons[1..icons.len() - 1];
    let payload_len = if with_check_digit {
        encoded_digits
            .len()
            .checked_sub(1)
            .ok_or(SemCodeError::TooFewIcons)?
    } else {
        encoded_digits.len()
    };

    let mut decoded = String::with_capacity(payload_len);
    for icon in &encoded_digits[..payload_len] {
        if icon.icon_type > 9 {
            return Err(SemCodeError::InvalidNumericInput);
        }
        let digit = (icon.icon_type + 10 - offset) % 10;
        decoded.push(char::from(b'0' + digit));
    }

    if with_check_digit {
        let check_icon = encoded_digits[payload_len];
        if check_icon.icon_type > 9 {
            return Err(SemCodeError::InvalidNumericInput);
        }
        let actual = (check_icon.icon_type + 10 - offset) % 10;
        let expected = numeric_check_digit(&decoded);
        if actual != expected {
            return Err(SemCodeError::InvalidNumericChecksum);
        }
    }

    Ok(decoded)
}

pub fn render_svg(icons: &[IconCode], options: RenderOptions) -> String {
    let columns = options
        .columns
        .unwrap_or_else(|| square_columns(icons.len()));
    let rows = icons.len().div_ceil(columns);
    let label_extra = if options.show_debug_labels { 18 } else { 0 };
    let marker_extra = if options.show_start_end { 22 } else { 0 };
    let cell_height = options.icon_size + label_extra;
    let step_x = options.icon_size + options.icon_spacing;
    let step_y = cell_height + options.icon_spacing;
    let width = options.margin * 2
        + columns as u32 * options.icon_size
        + columns.saturating_sub(1) as u32 * options.icon_spacing;
    let height = options.margin * 2
        + rows as u32 * cell_height
        + rows.saturating_sub(1) as u32 * options.icon_spacing;
    let view_width = width;
    let view_height = height + marker_extra;
    let origin_y = options.margin + marker_extra;

    let mut svg = String::new();
    svg.push_str(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {view_width} {view_height}" width="{view_width}" height="{view_height}" role="img">
<title>SemCode visual preview</title>
"#
    ));
    svg.push_str(&render_background_defs(options.background));
    svg.push_str(&render_background(
        options.background,
        view_width,
        view_height,
    ));
    svg.push_str(
        r#"
<g>
"#,
    );

    if options.show_start_end && !icons.is_empty() {
        let start_x = options.margin + options.icon_size / 2;
        let end_col = (icons.len() - 1) % columns;
        let end_row = (icons.len() - 1) / columns;
        let end_x = options.margin + end_col as u32 * step_x + options.icon_size / 2;
        let end_y = origin_y + end_row as u32 * step_y + options.icon_size + 15;
        svg.push_str(&format!(
            r##"<text x="{start_x}" y="18" text-anchor="middle" font-family="monospace" font-size="12" fill="#0f766e">START</text>
<path d="M{start_x} 22 L{start_x} {origin_y}" fill="none" stroke="#0f766e" stroke-width="2"/>
<text x="{end_x}" y="{end_y}" text-anchor="middle" font-family="monospace" font-size="12" fill="#b91c1c">END</text>
"##
        ));
    }

    for (index, icon) in icons.iter().enumerate() {
        let col = index % columns;
        let row = index / columns;
        let x = options.margin + col as u32 * step_x;
        let y = origin_y + row as u32 * step_y;
        let rotation = u16::from(icon.rotation) * 90;
        let mirror_scale = if icon.mirror { -1 } else { 1 };
        let pack = icon_pack_for_theme(options.theme);
        let path = pack.paths[icon.icon_type as usize];
        let path_style = icon_path_style(pack.style);
        let overflow = if options.clip_icons {
            "hidden"
        } else {
            "visible"
        };

        svg.push_str(&format!(
            r#"<svg x="{x}" y="{y}" width="{size}" height="{size}" viewBox="0 0 64 64" overflow="{overflow}">
  <g transform="translate(32 32) rotate({rotation}) scale({mirror_scale} 1) translate(-32 -32)">
    <path d="{path}" {path_style}/>
  </g>
</svg>
"#,
            size = options.icon_size
        ));

        if options.show_debug_labels {
            let label_x = x + options.icon_size / 2;
            let label_y = y + options.icon_size + 13;
            svg.push_str(&format!(
                r##"<text x="{label_x}" y="{label_y}" text-anchor="middle" font-family="monospace" font-size="10" fill="#374151">#{index:03} v{:03} {:07b}</text>
"##,
                icon.value(),
                icon.value()
            ));
        }
    }

    svg.push_str("</g>\n</svg>\n");
    svg
}

pub fn render_theme_sheet(theme: Theme, icon_size: u32, icon_spacing: u32, margin: u32) -> String {
    let icons: Vec<IconCode> = (0..16)
        .map(|icon_type| IconCode {
            icon_type,
            rotation: 0,
            mirror: false,
        })
        .collect();

    render_svg(
        &icons,
        RenderOptions {
            theme,
            icon_size,
            icon_spacing,
            columns: Some(4),
            margin,
            show_debug_labels: false,
            show_start_end: false,
            background: BackgroundStyle::PlainWhite,
            clip_icons: false,
        },
    )
}

pub fn render_numeric_offset_codebook_svg(theme: Theme) -> String {
    let margin = 42u32;
    let cell_w = 92u32;
    let cell_h = 88u32;
    let start_y = 96u32;
    let map_y = 250u32;
    let width = margin * 2 + 11 * cell_w;
    let height = map_y + 11 * cell_h + margin;
    let pack = icon_pack_for_theme(theme);
    let path_style = icon_path_style(pack.style);

    let mut svg = String::new();
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img">
<title>Numeric Offset Codebook</title>
<rect width="100%" height="100%" fill="white"/>
<text x="{margin}" y="30" font-family="monospace" font-size="20" font-weight="700" fill="#111827">Numeric Offset Codebook - {theme:?}</text>
<text x="{margin}" y="56" font-family="monospace" font-size="13" fill="#374151">START encodes offset. Encoded icon = (digit + offset) % 10. Rotation/mirror on digit icons are visual noise only.</text>
<text x="{margin}" y="82" font-family="monospace" font-size="13" fill="#374151">Rows are original digits 0-9; columns are START offsets 0-9.</text>
"##
    ));

    svg.push_str(&format!(
        r##"<text x="{margin}" y="{start_label_y}" font-family="monospace" font-size="14" font-weight="700" fill="#111827">START / END</text>
"##,
        start_label_y = start_y - 12
    ));

    for offset in 0..10 {
        let icon = numeric_start_icon(offset);
        let x = margin + (offset + 1) as u32 * cell_w + 17;
        let y = start_y;
        svg.push_str(&format!(
            r##"<text x="{label_x}" y="{header_y}" text-anchor="middle" font-family="monospace" font-size="12" fill="#111827">offset {offset}</text>
"##,
            label_x = x + 24,
            header_y = y - 10
        ));
        push_icon_svg(&mut svg, x, y, 48, icon, pack, &path_style);
        svg.push_str(&format!(
            r##"<text x="{label_x}" y="{text_y}" text-anchor="middle" font-family="monospace" font-size="10" fill="#6b7280">S T{icon_type} R{rotation} M{mirror}</text>
"##,
            label_x = x + 24,
            text_y = y + 62,
            icon_type = icon.icon_type,
            rotation = u16::from(icon.rotation) * 90,
            mirror = u8::from(icon.mirror)
        ));
    }

    let end_icon = IconCode {
        icon_type: 15,
        rotation: 0,
        mirror: false,
    };
    let end_x = margin + 17;
    push_icon_svg(&mut svg, end_x, start_y, 48, end_icon, pack, &path_style);
    svg.push_str(&format!(
        r##"<text x="{x}" y="{y}" text-anchor="middle" font-family="monospace" font-size="11" fill="#111827">END T15</text>
"##,
        x = end_x + 24,
        y = start_y + 62
    ));

    svg.push_str(&format!(
        r##"<text x="{margin}" y="{map_title_y}" font-family="monospace" font-size="14" font-weight="700" fill="#111827">Digit Mapping Matrix</text>
"##,
        map_title_y = map_y - 34
    ));

    for offset in 0..10 {
        let x = margin + (offset + 1) as u32 * cell_w + cell_w / 2;
        svg.push_str(&format!(
            r##"<text x="{x}" y="{y}" text-anchor="middle" font-family="monospace" font-size="12" fill="#111827">offset {offset}</text>
"##,
            y = map_y - 10
        ));
    }

    for digit in 0..10 {
        let y = map_y + digit as u32 * cell_h;
        svg.push_str(&format!(
            r##"<text x="{x}" y="{label_y}" text-anchor="middle" font-family="monospace" font-size="12" fill="#111827">digit {digit}</text>
"##,
            x = margin + cell_w / 2,
            label_y = y + 38
        ));

        for offset in 0..10 {
            let encoded = (digit + offset) % 10;
            let x = margin + (offset + 1) as u32 * cell_w + 17;
            svg.push_str(&format!(
                r##"<rect x="{rect_x}" y="{rect_y}" width="78" height="78" fill="#ffffff" stroke="#e5e7eb"/>
"##,
                rect_x = x - 7,
                rect_y = y - 5
            ));
            push_icon_svg(
                &mut svg,
                x,
                y,
                46,
                IconCode {
                    icon_type: encoded,
                    rotation: 0,
                    mirror: false,
                },
                pack,
                &path_style,
            );
            svg.push_str(&format!(
                r##"<text x="{text_x}" y="{text_y}" text-anchor="middle" font-family="monospace" font-size="10" fill="#374151">T{encoded} = ({digit}+{offset})%10</text>
"##,
                text_x = x + 23,
                text_y = y + 62
            ));
        }
    }

    svg.push_str("</svg>\n");
    svg
}

fn render_background_defs(background: BackgroundStyle) -> String {
    match background {
        BackgroundStyle::Transparent | BackgroundStyle::PlainWhite => String::new(),
        BackgroundStyle::TelegramGreen => {
            let mut defs = String::from(
                r##"<defs>
  <linearGradient id="semcode-bg" x1="0" y1="0" x2="1" y2="1">
    <stop offset="0%" stop-color="#9bcf9d"/>
    <stop offset="46%" stop-color="#89bd95"/>
    <stop offset="100%" stop-color="#72aa87"/>
  </linearGradient>
  <pattern id="semcode-doodle" width="220" height="180" patternUnits="userSpaceOnUse">
    <rect width="220" height="180" fill="none"/>
"##,
            );

            for (index, path) in CUSTOM_LINE_ICON_PATHS.iter().take(8).enumerate() {
                let x = 16 + (index % 4) as u32 * 52;
                let y = 12 + (index / 4) as u32 * 78;
                let rotation = [12, -18, 24, -8, -25, 15, -12, 20][index];
                defs.push_str(&format!(
                    r##"    <g transform="translate({x} {y}) rotate({rotation} 24 24) scale(0.72)" opacity="0.16">
      <path d="{path}" fill="none" stroke="#2f7f62" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round"/>
    </g>
"##
                ));
            }

            defs.push_str(
                r##"  </pattern>
</defs>
"##,
            );
            defs
        }
    }
}

fn render_background(background: BackgroundStyle, width: u32, height: u32) -> String {
    match background {
        BackgroundStyle::Transparent => String::new(),
        BackgroundStyle::PlainWhite => r#"<rect width="100%" height="100%" fill="white"/>
"#
        .to_string(),
        BackgroundStyle::TelegramGreen => format!(
            r##"<rect width="100%" height="100%" fill="url(#semcode-bg)"/>
<rect width="{width}" height="{height}" fill="url(#semcode-doodle)"/>
"##
        ),
    }
}

fn push_icon_svg(
    svg: &mut String,
    x: u32,
    y: u32,
    size: u32,
    icon: IconCode,
    pack: IconPack,
    path_style: &str,
) {
    let rotation = u16::from(icon.rotation) * 90;
    let mirror_scale = if icon.mirror { -1 } else { 1 };
    let path = pack.paths[icon.icon_type as usize];

    svg.push_str(&format!(
        r#"<svg x="{x}" y="{y}" width="{size}" height="{size}" viewBox="0 0 64 64" overflow="visible">
  <g transform="translate(32 32) rotate({rotation}) scale({mirror_scale} 1) translate(-32 -32)">
    <path d="{path}" {path_style}/>
  </g>
</svg>
"#
    ));
}

fn numeric_start_icon(offset: u8) -> IconCode {
    IconCode {
        icon_type: 10 + offset / 8,
        rotation: (offset % 8) / 2,
        mirror: offset % 2 == 1,
    }
}

fn numeric_offset_from_start(icon: IconCode) -> Result<u8, SemCodeError> {
    if icon.icon_type != 10 && icon.icon_type != 11 {
        return Err(SemCodeError::InvalidNumericStart);
    }

    let offset = (icon.icon_type - 10) * 8 + icon.rotation * 2 + u8::from(icon.mirror);
    if offset > 9 {
        return Err(SemCodeError::InvalidNumericStart);
    }

    Ok(offset)
}

fn randomized_digit_icon(icon_type: u8, rng: &mut SmallRng) -> IconCode {
    IconCode {
        icon_type,
        rotation: rng.next_u8() % 4,
        mirror: rng.next_bool(),
    }
}

fn randomized_end_icon(rng: &mut SmallRng) -> IconCode {
    IconCode {
        icon_type: 15,
        rotation: rng.next_u8() % 4,
        mirror: rng.next_bool(),
    }
}

fn numeric_check_digit(digits: &str) -> u8 {
    let sum = digits.bytes().enumerate().fold(0u16, |sum, (index, byte)| {
        sum + u16::from(byte - b'0') * ((index as u16 % 7) + 1)
    });
    (sum % 10) as u8
}

#[derive(Debug, Clone, Copy)]
struct SmallRng {
    state: u64,
}

impl SmallRng {
    fn new(seed: u64) -> Self {
        Self {
            state: seed ^ 0x9e37_79b9_7f4a_7c15,
        }
    }

    fn next_u8(&mut self) -> u8 {
        self.state = self
            .state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (self.state >> 56) as u8
    }

    fn next_bool(&mut self) -> bool {
        (self.next_u8() & 1) == 1
    }
}

pub fn render_codebook_svg(theme: Theme) -> String {
    let cell_w = 92u32;
    let cell_h = 104u32;
    let margin = 42u32;
    let header_h = 82u32;
    let width = margin * 2 + 16 * cell_w;
    let height = margin * 2 + header_h + 8 * cell_h;
    let pack = icon_pack_for_theme(theme);
    let path_style = icon_path_style(pack.style);

    let mut svg = String::new();
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img">
<title>SemCode codebook</title>
<rect width="100%" height="100%" fill="white"/>
<text x="{margin}" y="28" font-family="monospace" font-size="20" font-weight="700" fill="#111827">SemCode Codebook - {theme:?}</text>
<text x="{margin}" y="54" font-family="monospace" font-size="13" fill="#374151">value = icon_type(4 bits) + rotation(2 bits) + mirror(1 bit). Read rows left to right, top to bottom.</text>
"##
    ));

    for icon_type in 0..16 {
        let x = margin + icon_type as u32 * cell_w + cell_w / 2;
        svg.push_str(&format!(
            r##"<text x="{x}" y="{header_y}" text-anchor="middle" font-family="monospace" font-size="12" fill="#111827">T{icon_type:02}</text>
<text x="{x}" y="{bits_y}" text-anchor="middle" font-family="monospace" font-size="10" fill="#6b7280">{icon_type:04b}</text>
"##,
            header_y = margin + header_h - 30,
            bits_y = margin + header_h - 14
        ));
    }

    for transform in 0..8 {
        let rotation = transform / 2;
        let mirror = transform % 2 == 1;
        let row_y = margin + header_h + transform as u32 * cell_h;
        let label = format!("R{} M{}", u16::from(rotation) * 90, u8::from(mirror));
        svg.push_str(&format!(
            r##"<text x="10" y="{label_y}" font-family="monospace" font-size="12" fill="#374151">{label}</text>
"##,
            label_y = row_y + 50
        ));

        for icon_type in 0..16 {
            let icon = IconCode {
                icon_type,
                rotation,
                mirror,
            };
            let x = margin + icon_type as u32 * cell_w + 14;
            let y = row_y + 8;
            let value = icon.value();
            let rotation_deg = u16::from(rotation) * 90;
            let mirror_scale = if mirror { -1 } else { 1 };
            let path = pack.paths[icon_type as usize];

            svg.push_str(&format!(
                r##"<rect x="{rect_x}" y="{rect_y}" width="78" height="94" fill="#ffffff" stroke="#e5e7eb"/>
<svg x="{x}" y="{y}" width="50" height="50" viewBox="0 0 64 64" overflow="visible">
  <g transform="translate(32 32) rotate({rotation_deg}) scale({mirror_scale} 1) translate(-32 -32)">
    <path d="{path}" {path_style}/>
  </g>
</svg>
<text x="{label_x}" y="{value_y}" text-anchor="middle" font-family="monospace" font-size="10" fill="#111827">v{value:03}</text>
<text x="{label_x}" y="{bits_y}" text-anchor="middle" font-family="monospace" font-size="9" fill="#6b7280">{value:07b}</text>
"##,
                rect_x = x - 6,
                rect_y = row_y + 2,
                label_x = x + 25,
                value_y = row_y + 76,
                bits_y = row_y + 90,
            ));
        }
    }

    svg.push_str("</svg>\n");
    svg
}

fn build_frame(data: &[u8], options: EncodeOptions) -> Result<Vec<u8>, SemCodeError> {
    let payload_len =
        u32::try_from(data.len()).map_err(|_| SemCodeError::PayloadTooLarge(data.len()))?;
    let icon_count = estimate_icon_count(data.len())?;
    let icon_count_u16 =
        u16::try_from(icon_count).map_err(|_| SemCodeError::IconCountOverflow(icon_count))?;

    let mut frame = Vec::with_capacity(HEADER_LEN + data.len() + CRC_LEN);
    frame.extend_from_slice(&MAGIC);
    frame.push(((options.theme as u8) << 4) | VERSION);
    frame.push(options.icon_size);
    frame.extend_from_slice(&icon_count_u16.to_be_bytes());
    frame.extend_from_slice(&payload_len.to_be_bytes());
    frame.extend_from_slice(data);

    let checksum = crc64_iso(&frame);
    frame.extend_from_slice(&checksum.to_be_bytes());
    Ok(frame)
}

fn square_columns(icon_count: usize) -> usize {
    if icon_count == 0 {
        return 1;
    }

    let root = (icon_count as f64).sqrt().ceil() as usize;
    root.max(1)
}

fn icon_pack_for_theme(theme: Theme) -> IconPack {
    match theme {
        Theme::Animals => IconPack {
            paths: &ANIMAL_ICON_PATHS,
            style: IconRenderStyle::Fill,
        },
        Theme::Custom => IconPack {
            paths: &CUSTOM_LINE_ICON_PATHS,
            style: IconRenderStyle::Stroke {
                width: "3.5",
                opacity: "1",
            },
        },
        Theme::Fruit => IconPack {
            paths: &FRUIT_ICON_PATHS,
            style: IconRenderStyle::Stroke {
                width: "2",
                opacity: "0.8",
            },
        },
        Theme::Plants | Theme::City | Theme::Tech | Theme::Food | Theme::Space => IconPack {
            paths: &GEOMETRIC_ICON_PATHS,
            style: IconRenderStyle::Fill,
        },
    }
}

fn icon_path_style(style: IconRenderStyle) -> String {
    match style {
        IconRenderStyle::Fill => r#"fill="black""#.to_string(),
        IconRenderStyle::Stroke { width, opacity } => format!(
            r#"fill="none" stroke="black" stroke-opacity="{opacity}" stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round""#
        ),
    }
}

fn parse_header(bytes: &[u8]) -> Result<FrameInfo, SemCodeError> {
    if bytes.len() < HEADER_LEN {
        return Err(SemCodeError::TooFewIcons);
    }
    if bytes[0..2] != MAGIC {
        return Err(SemCodeError::InvalidMagic);
    }

    let version_theme = bytes[2];
    let version = version_theme & 0x0f;
    if version != VERSION {
        return Err(SemCodeError::UnsupportedVersion(version));
    }

    Ok(FrameInfo {
        theme: Theme::try_from(version_theme >> 4)?,
        icon_size: bytes[3],
        icon_count: u16::from_be_bytes([bytes[4], bytes[5]]),
        payload_len: u32::from_be_bytes([bytes[6], bytes[7], bytes[8], bytes[9]]),
    })
}

fn bytes_to_icons(bytes: &[u8]) -> Result<Vec<IconCode>, SemCodeError> {
    let mut icons = Vec::with_capacity((bytes.len() * 8).div_ceil(7));
    let mut buffer = 0u16;
    let mut bit_count = 0u8;

    for byte in bytes {
        buffer = (buffer << 8) | u16::from(*byte);
        bit_count += 8;

        while bit_count >= 7 {
            let shift = bit_count - 7;
            let value = ((buffer >> shift) & 0x7f) as u8;
            icons.push(IconCode::from_value(value)?);
            buffer &= (1u16 << shift) - 1;
            bit_count = shift;
        }
    }

    if bit_count > 0 {
        let value = ((buffer << (7 - bit_count)) & 0x7f) as u8;
        icons.push(IconCode::from_value(value)?);
    }

    Ok(icons)
}

fn icons_to_bytes(icons: &[IconCode]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity((icons.len() * 7) / 8);
    let mut buffer = 0u16;
    let mut bit_count = 0u8;

    for icon in icons {
        buffer = (buffer << 7) | u16::from(icon.value());
        bit_count += 7;

        while bit_count >= 8 {
            let shift = bit_count - 8;
            bytes.push(((buffer >> shift) & 0xff) as u8);
            buffer &= (1u16 << shift) - 1;
            bit_count = shift;
        }
    }

    bytes
}

pub fn crc64_iso(bytes: &[u8]) -> u64 {
    let mut crc = 0u64;

    for byte in bytes {
        crc ^= u64::from(*byte);
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ CRC64_ISO_POLY;
            } else {
                crc >>= 1;
            }
        }
    }

    crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_code_roundtrip_all_states() {
        for value in 0..=0x7f {
            let icon = IconCode::from_value(value).unwrap();
            assert_eq!(icon.value(), value);
        }
    }

    #[test]
    fn bitstream_roundtrip_keeps_padding_out_of_payload() {
        let data = b"hello semcode";
        let icons = encode(data, EncodeOptions::default()).unwrap();
        assert_eq!(decode(&icons).unwrap(), data);
    }

    #[test]
    fn frame_info_is_recoverable_from_icons() {
        let options = EncodeOptions {
            theme: Theme::Tech,
            icon_size: 48,
        };
        let icons = encode(b"abc", options).unwrap();
        let info = frame_info_from_icons(&icons).unwrap();

        assert_eq!(info.theme, Theme::Tech);
        assert_eq!(info.icon_size, 48);
        assert_eq!(usize::from(info.icon_count), icons.len());
        assert_eq!(info.payload_len, 3);
    }

    #[test]
    fn detects_corruption_with_crc() {
        let mut icons = encode(b"protected", EncodeOptions::default()).unwrap();
        let icon = icons.get_mut(13).unwrap();
        icon.mirror = !icon.mirror;

        assert_eq!(decode(&icons), Err(SemCodeError::CrcMismatch));
    }

    #[test]
    fn supports_empty_payload() {
        let icons = encode(b"", EncodeOptions::default()).unwrap();
        assert_eq!(decode(&icons).unwrap(), b"");
    }

    #[test]
    fn estimates_icon_count() {
        let icons = encode(b"12345", EncodeOptions::default()).unwrap();
        assert_eq!(estimate_icon_count(5).unwrap(), icons.len());
    }

    #[test]
    fn renders_svg_preview() {
        let icons = encode(b"visual", EncodeOptions::default()).unwrap();
        let svg = render_svg(
            &icons,
            RenderOptions {
                columns: Some(4),
                ..RenderOptions::default()
            },
        );

        assert!(svg.starts_with("<svg "));
        assert!(svg.contains("<path d="));
        assert!(svg.contains("rotate("));
        assert!(svg.ends_with("</svg>\n"));
    }

    #[test]
    fn renders_custom_theme_sheet() {
        let svg = render_theme_sheet(Theme::Custom, 64, 16, 24);

        assert!(svg.contains(r#"stroke="black""#));
        assert!(svg.contains(r#"fill="none""#));
    }

    #[test]
    fn renders_fruit_theme_with_light_strokes() {
        let svg = render_theme_sheet(Theme::Fruit, 64, 16, 24);

        assert!(svg.contains(r#"stroke-width="2""#));
        assert!(svg.contains(r#"stroke-opacity="0.8""#));
    }

    #[test]
    fn numeric_offset_roundtrip() {
        let icons = encode_numeric_offset(
            "20260526012345",
            NumericOffsetOptions {
                offset: 7,
                seed: 42,
                ..NumericOffsetOptions::default()
            },
        )
        .unwrap();

        assert_eq!(
            decode_numeric_offset(&icons, true).unwrap(),
            "20260526012345"
        );
        assert_eq!(numeric_offset_from_start(icons[0]).unwrap(), 7);
        assert_eq!(icons.last().unwrap().icon_type, 15);
    }

    #[test]
    fn numeric_offset_detects_bad_checksum() {
        let mut icons = encode_numeric_offset(
            "123456",
            NumericOffsetOptions {
                offset: 4,
                seed: 7,
                ..NumericOffsetOptions::default()
            },
        )
        .unwrap();
        let check_index = icons.len() - 2;
        icons[check_index].icon_type = (icons[check_index].icon_type + 1) % 10;

        assert_eq!(
            decode_numeric_offset(&icons, true),
            Err(SemCodeError::InvalidNumericChecksum)
        );
    }

    #[test]
    fn renders_numeric_offset_codebook() {
        let svg = render_numeric_offset_codebook_svg(Theme::Fruit);

        assert!(svg.contains("Numeric Offset Codebook"));
        assert!(svg.contains("START / END"));
        assert!(svg.contains("Digit Mapping Matrix"));
        assert!(svg.contains("T7 = (0+7)%10"));
    }

    #[test]
    fn render_uses_cell_viewports_for_transforms() {
        let icons = vec![IconCode {
            icon_type: 5,
            rotation: 1,
            mirror: true,
        }];
        let svg = render_svg(
            &icons,
            RenderOptions {
                theme: Theme::Custom,
                ..RenderOptions::default()
            },
        );

        assert!(svg.contains(r#"viewBox="0 0 64 64" overflow="visible""#));
        assert!(svg.contains(r#"translate(32 32) rotate(90) scale(-1 1) translate(-32 -32)"#));
        assert!(!svg.contains("translate(-64 0)"));
    }

    #[test]
    fn renders_telegram_green_background() {
        let svg = render_svg(
            &[IconCode {
                icon_type: 0,
                rotation: 0,
                mirror: false,
            }],
            RenderOptions {
                theme: Theme::Custom,
                background: BackgroundStyle::TelegramGreen,
                ..RenderOptions::default()
            },
        );

        assert!(svg.contains(r#"linearGradient id="semcode-bg""#));
        assert!(svg.contains(r#"pattern id="semcode-doodle""#));
    }
}
