//! The networks and tokens that a card shows when it is given none.

use super::{Chain, Token};
use crate::{Theme, prelude::*};

pub(super) fn chains(theme: &Theme) -> Vec<Chain> {
    let (on_primary, muted) = (theme.primary_foreground, theme.muted_foreground);
    let red = theme.destructive;
    let secondary = (theme.secondary, theme.secondary_foreground);
    [
        ("eth", "Ethereum", "Ξ", (theme.primary, on_primary)),
        ("sol", "Solana", "◎", secondary),
        ("base", "Base", "B", (theme.accent, theme.accent_foreground)),
        ("arb", "Arbitrum", "A", (theme.muted, muted)),
        ("op", "Optimism", "O", (red, on_primary)),
        (
            "poly",
            "Polygon",
            "P",
            (alpha(theme.primary, 0.8), on_primary),
        ),
        ("bnb", "BNB", "B", secondary),
        ("avax", "Avalanche", "A", (alpha(red, 0.8), on_primary)),
    ]
    .map(|(id, name, symbol, (color, text))| Chain::new(id, name, symbol).tone(color, text))
    .into()
}

pub(super) fn tokens() -> Vec<Token> {
    let token =
        |id, symbol, name, chain, balance| Token::new(id, symbol, name, chain).balance(balance);
    vec![
        token("eth-eth", "ETH", "Ether", "eth", 1.245)
            .usd(3142.)
            .popular(true),
        token("eth-weth", "WETH", "Wrapped Ether", "eth", 0.5)
            .usd(3142.)
            .popular(true),
        token("eth-usdc", "USDC", "USD Coin", "eth", 4521.)
            .usd(1.)
            .popular(true),
        token("eth-usdt", "USDT", "Tether", "eth", 2100.)
            .usd(1.)
            .popular(true),
        token("eth-dai", "DAI", "Dai Stablecoin", "eth", 800.)
            .usd(1.)
            .popular(true),
        token("eth-wbtc", "WBTC", "Wrapped Bitcoin", "eth", 0.04)
            .usd(96000.)
            .popular(true),
        token("eth-link", "LINK", "ChainLink Token", "eth", 120.)
            .usd(22.)
            .address("0x51...86ca")
            .trending(true),
        token("eth-aztec", "AZTEC", "AZTEC", "eth", 0.)
            .address("0xa2...62d2")
            .trending(true),
        token("eth-cfg", "CFG", "Centrifuge", "eth", 0.)
            .address("0xcc...8a94")
            .trending(true),
        token("eth-ondo", "ONDO", "Ondo", "eth", 0.)
            .address("0xfa...9be3")
            .trending(true),
        token("sol-sol", "SOL", "Solana", "sol", 12.4).usd(168.),
        token("sol-usdc", "USDC", "USD Coin", "sol", 985.32).usd(1.),
        token("base-eth", "ETH", "Ether", "base", 0.65).usd(3142.),
        token("base-usdc", "USDC", "USD Coin", "base", 1200.).usd(1.),
        token("arb-arb", "ARB", "Arbitrum", "arb", 800.).usd(0.95),
        token("arb-eth", "ETH", "Ether", "arb", 0.32).usd(3142.),
        token("op-op", "OP", "Optimism", "op", 450.).usd(2.8),
        token("poly-matic", "MATIC", "Polygon", "poly", 1500.).usd(0.75),
        token("bnb-bnb", "BNB", "BNB", "bnb", 0.).usd(620.),
        token("avax-avax", "AVAX", "Avalanche", "avax", 0.).usd(38.),
    ]
}
