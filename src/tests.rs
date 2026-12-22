use core::fmt::Write;

use crate::{Alpha, Case, Display, HexColor, ParseHexColorError};

#[test]
fn signs_are_not_digits() {
    for s in ["#+1+2+3", "#+F+F+F+F", "#-1-2-3", "#+12", "#+123"] {
        assert_eq!(
            HexColor::parse(s),
            Err(ParseHexColorError::InvalidDigit),
            "{s}"
        );
    }
}

#[test]
fn text_that_is_not_ascii_is_refused() {
    // Each is as many bytes long as a color, some splitting a character between two
    // components.
    for s in ["#é1", "#aébcd", "#é1234", "#💜💜"] {
        assert_eq!(
            HexColor::parse(s),
            Err(ParseHexColorError::InvalidDigit),
            "{s}"
        );
    }
}

#[test]
fn malformed_input_is_refused() {
    assert_eq!(HexColor::parse(""), Err(ParseHexColorError::Empty));
    for s in [
        "#",
        "#12",
        "#12345",
        "#1234567",
        "#123456789",
        "123456",
        "FFF",
        " #FFF",
    ] {
        assert_eq!(
            HexColor::parse(s),
            Err(ParseHexColorError::InvalidFormat),
            "{s}"
        );
    }
    for s in ["#FFFF", "#FFFFFFFF"] {
        assert_eq!(
            HexColor::parse_rgb(s),
            Err(ParseHexColorError::InvalidFormat),
            "{s}"
        );
    }
    for s in ["#FFF", "#FFFFFF"] {
        assert_eq!(
            HexColor::parse_rgba(s),
            Err(ParseHexColorError::InvalidFormat),
            "{s}"
        );
    }
}

#[test]
fn every_byte_round_trips_in_every_component() {
    for v in 0..=u8::MAX {
        let w = !v;
        for color in [HexColor::rgb(v, w, v), HexColor::rgba(w, v, w, v)] {
            for case in [Case::Upper, Case::Lower] {
                let shown = color.display().with_case(case).to_string();
                assert_eq!(shown.parse(), Ok(color), "{shown}");
            }
        }
    }
}

#[test]
fn only_hidden_alpha_is_lost() {
    let color = HexColor::rgba(0x0A, 0xBC, 0xDE, 0x0F);
    let show = |color, alpha| Display::new(color).with_alpha(alpha).to_string();
    assert_eq!(show(color, Alpha::Hidden), "#0ABCDE");
    assert_eq!(show(color, Alpha::Visible), "#0ABCDE0F");
    assert_eq!(show(color, Alpha::Auto), "#0ABCDE0F");
    assert_eq!(show(color.with_a(255), Alpha::Visible), "#0ABCDEFF");
    assert_eq!(show(color.with_a(255), Alpha::Auto), "#0ABCDE");
}

#[test]
fn display_honors_width() {
    let mut s = String::new();
    write!(
        s,
        "[{:>9}] [{:<9}]",
        HexColor::RED,
        HexColor::RED.display_rgb()
    )
    .unwrap();
    assert_eq!(s, "[  #FF0000] [#FF0000  ]");
}

#[test]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn scale_rounds_as_std_does() {
    let factors = [
        0.0,
        0.1,
        0.499_999_97,
        0.5,
        0.9,
        1.0,
        1.1,
        1.5,
        300.0,
        -1.0,
        f32::NAN,
        f32::INFINITY,
    ];
    for v in 0..=u8::MAX {
        for f in factors {
            let expected = (f32::from(v) * f).min(255.0).round() as u8;
            assert_eq!(
                HexColor::achromatic(v).scale(f),
                HexColor::achromatic(expected),
                "{v} * {f}"
            );
        }
    }
}

#[cfg(feature = "sqlx")]
mod sqlx {
    use sqlx::{Connection, Error, SqliteConnection};

    use crate::HexColor;

    #[tokio::test]
    async fn stored_as_an_integer_and_read_back() -> sqlx::Result<()> {
        let mut conn = SqliteConnection::connect("sqlite::memory:").await?;
        for (color, stored) in [
            (HexColor::rgba(0x12, 0x34, 0x56, 0x78), 0x1234_5678),
            (HexColor::rgba(0x7F, 0xFF, 0xFF, 0xFF), i32::MAX),
            (HexColor::rgba(0x80, 0x00, 0x00, 0x00), i32::MIN),
            (HexColor::RED, -16_776_961),
            (HexColor::WHITE, -1),
            (HexColor::CLEAR, 0),
        ] {
            let row: (HexColor, i32, String) = sqlx::query_as("SELECT $1, $1, typeof($1)")
                .bind(color)
                .fetch_one(&mut conn)
                .await?;
            assert_eq!(row, (color, stored, "integer".to_owned()));
        }
        let null: Option<HexColor> = sqlx::query_scalar("SELECT $1")
            .bind(None::<HexColor>)
            .fetch_one(&mut conn)
            .await?;
        assert_eq!(null, None);
        Ok(())
    }

    #[tokio::test]
    async fn text_is_not_read_as_a_color() -> sqlx::Result<()> {
        let mut conn = SqliteConnection::connect("sqlite::memory:").await?;
        let read = sqlx::query_scalar::<_, HexColor>("SELECT '#FF0000'")
            .fetch_one(&mut conn)
            .await;
        assert!(matches!(read, Err(Error::ColumnDecode { .. })), "{read:?}");
        Ok(())
    }
}
