//! Plan FIX Neo Geo, fenêtre utile 40 × 28 à partir de la ligne 2.
//! Les callbacks ciblent respectivement le registre d'adresse et le port de données.
#[inline(always)]
pub const fn at(x: u16, y: u16) -> u16 {
    0x7002 + (x << 5) + y
}
#[inline(always)]
pub fn page(start: u16, palette: u16, mut address: impl FnMut(u16), mut data: impl FnMut(u16)) {
    for x in 0..40 {
        address(at(x, 0));
        for y in 0..28 {
            data(if start == 0 {
                0
            } else {
                (palette << 12) + start + x * 28 + y
            });
        }
    }
}
/// Une tuile par octet. Fournir une chaîne déjà convertie dans la police.
#[inline(always)]
pub fn text(x: u16, y: u16, palette: u16, bytes: &[u8], mut cell: impl FnMut(u16, u16, u16)) {
    for (i, &c) in bytes.iter().enumerate() {
        cell(x + i as u16, y, (palette << 12) + c as u16);
    }
}
/// Décimal à largeur fixe, chiffres de poids faible, complété à gauche par des zéros.
/// 52429/2^19 donne le quotient exact par 10 sur les 65536 valeurs u16.
#[inline(always)]
pub fn decimal(
    x: u16,
    y: u16,
    palette: u16,
    mut value: u16,
    places: u16,
    mut cell: impl FnMut(u16, u16, u16),
) {
    for j in 0..places {
        let q = ((value as u32 * 52429) >> 19) as u16;
        cell(
            x + places - 1 - j,
            y,
            (palette << 12) + 48 + (value - q * 10),
        );
        value = q;
    }
}
#[inline(always)]
pub fn column<const ROWS: u16>(
    x: u16,
    y: u16,
    base: u16,
    mut address: impl FnMut(u16),
    mut data: impl FnMut(u16),
) {
    address(at(x, y));
    for n in 0..ROWS {
        data(base + n);
    }
}
