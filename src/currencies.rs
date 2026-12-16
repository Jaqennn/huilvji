use std::collections::HashMap;

#[derive(Debug, Clone, Copy)]
pub struct CurrencyInfo {
    pub code: &'static str,
    pub zh_name: &'static str,
    pub en_name: &'static str,
    /// Soft accent color (RGB) used for the rounded currency code badge.
    pub accent_rgb: [u8; 3],
    /// Built-in fallback rate relative to 1 USD (used only on first launch before first network sync).
    pub fallback_usd_rate: f64,
}

pub const DEFAULT_CURRENCIES: &[&str] = &["CNY", "USD", "JPY", "TRY"];

/// 60 major global currencies with Chinese & English names, soft badge accents, and baseline USD rates.
pub const CURRENCIES: &[CurrencyInfo] = &[
    // Default 4
    CurrencyInfo { code: "CNY", zh_name: "人民币", en_name: "Chinese Yuan", accent_rgb: [217, 56, 58], fallback_usd_rate: 7.24 },
    CurrencyInfo { code: "USD", zh_name: "美元", en_name: "US Dollar", accent_rgb: [37, 114, 224], fallback_usd_rate: 1.00 },
    CurrencyInfo { code: "JPY", zh_name: "日元", en_name: "Japanese Yen", accent_rgb: [224, 82, 122], fallback_usd_rate: 154.0 },
    CurrencyInfo { code: "TRY", zh_name: "土耳其里拉", en_name: "Turkish Lira", accent_rgb: [212, 85, 42], fallback_usd_rate: 34.5 },

    // Major Global & Regional
    CurrencyInfo { code: "EUR", zh_name: "欧元", en_name: "Euro", accent_rgb: [46, 98, 214], fallback_usd_rate: 0.94 },
    CurrencyInfo { code: "GBP", zh_name: "英镑", en_name: "British Pound", accent_rgb: [108, 72, 204], fallback_usd_rate: 0.79 },
    CurrencyInfo { code: "HKD", zh_name: "港币", en_name: "Hong Kong Dollar", accent_rgb: [198, 58, 122], fallback_usd_rate: 7.78 },
    CurrencyInfo { code: "TWD", zh_name: "新台币", en_name: "New Taiwan Dollar", accent_rgb: [34, 134, 188], fallback_usd_rate: 32.5 },
    CurrencyInfo { code: "MOP", zh_name: "澳门元", en_name: "Macanese Pataca", accent_rgb: [26, 148, 122], fallback_usd_rate: 8.01 },
    CurrencyInfo { code: "KRW", zh_name: "韩元", en_name: "South Korean Won", accent_rgb: [52, 118, 206], fallback_usd_rate: 1395.0 },
    CurrencyInfo { code: "AUD", zh_name: "澳元", en_name: "Australian Dollar", accent_rgb: [28, 146, 108], fallback_usd_rate: 1.54 },
    CurrencyInfo { code: "CAD", zh_name: "加元", en_name: "Canadian Dollar", accent_rgb: [208, 66, 66], fallback_usd_rate: 1.40 },
    CurrencyInfo { code: "SGD", zh_name: "新加坡元", en_name: "Singapore Dollar", accent_rgb: [214, 72, 92], fallback_usd_rate: 1.34 },
    CurrencyInfo { code: "CHF", zh_name: "瑞士法郎", en_name: "Swiss Franc", accent_rgb: [204, 52, 58], fallback_usd_rate: 0.88 },
    CurrencyInfo { code: "NZD", zh_name: "新西兰元", en_name: "New Zealand Dollar", accent_rgb: [36, 136, 152], fallback_usd_rate: 1.69 },

    // Asia-Pacific
    CurrencyInfo { code: "THB", zh_name: "泰铢", en_name: "Thai Baht", accent_rgb: [76, 108, 204], fallback_usd_rate: 34.6 },
    CurrencyInfo { code: "MYR", zh_name: "马来西亚林吉特", en_name: "Malaysian Ringgit", accent_rgb: [204, 132, 28], fallback_usd_rate: 4.46 },
    CurrencyInfo { code: "INR", zh_name: "印度卢比", en_name: "Indian Rupee", accent_rgb: [220, 118, 34], fallback_usd_rate: 84.4 },
    CurrencyInfo { code: "VND", zh_name: "越南盾", en_name: "Vietnamese Dong", accent_rgb: [206, 68, 56], fallback_usd_rate: 25400.0 },
    CurrencyInfo { code: "IDR", zh_name: "印尼盾", en_name: "Indonesian Rupiah", accent_rgb: [198, 64, 74], fallback_usd_rate: 15850.0 },
    CurrencyInfo { code: "PHP", zh_name: "菲律宾比索", en_name: "Philippine Peso", accent_rgb: [46, 118, 198], fallback_usd_rate: 58.8 },
    CurrencyInfo { code: "PKR", zh_name: "巴基斯坦卢比", en_name: "Pakistani Rupee", accent_rgb: [36, 142, 84], fallback_usd_rate: 277.8 },
    CurrencyInfo { code: "BDT", zh_name: "孟加拉塔卡", en_name: "Bangladeshi Taka", accent_rgb: [32, 136, 98], fallback_usd_rate: 119.5 },
    CurrencyInfo { code: "LKR", zh_name: "斯里兰卡卢比", en_name: "Sri Lankan Rupee", accent_rgb: [184, 116, 36], fallback_usd_rate: 291.0 },
    CurrencyInfo { code: "KHR", zh_name: "柬埔寨瑞尔", en_name: "Cambodian Riel", accent_rgb: [64, 104, 186], fallback_usd_rate: 4060.0 },
    CurrencyInfo { code: "KZT", zh_name: "哈萨克斯坦坚戈", en_name: "Kazakhstani Tenge", accent_rgb: [34, 152, 186], fallback_usd_rate: 495.0 },
    CurrencyInfo { code: "MNT", zh_name: "蒙古图格里克", en_name: "Mongolian Tugrik", accent_rgb: [58, 112, 188], fallback_usd_rate: 3420.0 },

    // Europe
    CurrencyInfo { code: "RUB", zh_name: "俄罗斯卢布", en_name: "Russian Ruble", accent_rgb: [52, 108, 196], fallback_usd_rate: 99.5 },
    CurrencyInfo { code: "SEK", zh_name: "瑞典克朗", en_name: "Swedish Krona", accent_rgb: [36, 124, 198], fallback_usd_rate: 10.95 },
    CurrencyInfo { code: "NOK", zh_name: "挪威克朗", en_name: "Norwegian Krone", accent_rgb: [198, 62, 72], fallback_usd_rate: 11.05 },
    CurrencyInfo { code: "DKK", zh_name: "丹麦克朗", en_name: "Danish Krone", accent_rgb: [196, 56, 68], fallback_usd_rate: 7.05 },
    CurrencyInfo { code: "PLN", zh_name: "波兰兹罗提", en_name: "Polish Zloty", accent_rgb: [204, 62, 82], fallback_usd_rate: 4.10 },
    CurrencyInfo { code: "CZK", zh_name: "捷克克朗", en_name: "Czech Koruna", accent_rgb: [56, 104, 188], fallback_usd_rate: 23.9 },
    CurrencyInfo { code: "HUF", zh_name: "匈牙利福林", en_name: "Hungarian Forint", accent_rgb: [46, 142, 92], fallback_usd_rate: 388.0 },
    CurrencyInfo { code: "RON", zh_name: "罗马尼亚列伊", en_name: "Romanian Leu", accent_rgb: [196, 134, 28], fallback_usd_rate: 4.71 },
    CurrencyInfo { code: "BGN", zh_name: "保加利亚列弗", en_name: "Bulgarian Lev", accent_rgb: [38, 144, 102], fallback_usd_rate: 1.85 },
    CurrencyInfo { code: "UAH", zh_name: "乌克兰格里夫纳", en_name: "Ukrainian Hryvnia", accent_rgb: [44, 124, 206], fallback_usd_rate: 41.3 },
    CurrencyInfo { code: "ISK", zh_name: "冰岛克朗", en_name: "Icelandic Krona", accent_rgb: [48, 114, 198], fallback_usd_rate: 138.0 },
    CurrencyInfo { code: "RSD", zh_name: "塞尔维亚第纳尔", en_name: "Serbian Dinar", accent_rgb: [176, 66, 84], fallback_usd_rate: 110.5 },

    // Americas
    CurrencyInfo { code: "MXN", zh_name: "墨西哥比索", en_name: "Mexican Peso", accent_rgb: [36, 144, 92], fallback_usd_rate: 20.3 },
    CurrencyInfo { code: "BRL", zh_name: "巴西雷亚尔", en_name: "Brazilian Real", accent_rgb: [34, 152, 88], fallback_usd_rate: 5.80 },
    CurrencyInfo { code: "ARS", zh_name: "阿根廷比索", en_name: "Argentine Peso", accent_rgb: [52, 152, 214], fallback_usd_rate: 1005.0 },
    CurrencyInfo { code: "CLP", zh_name: "智利比索", en_name: "Chilean Peso", accent_rgb: [198, 66, 72], fallback_usd_rate: 975.0 },
    CurrencyInfo { code: "COP", zh_name: "哥伦比亚比索", en_name: "Colombian Peso", accent_rgb: [204, 142, 26], fallback_usd_rate: 4410.0 },
    CurrencyInfo { code: "PEN", zh_name: "秘鲁索尔", en_name: "Peruvian Sol", accent_rgb: [196, 58, 66], fallback_usd_rate: 3.78 },
    CurrencyInfo { code: "UYU", zh_name: "乌拉圭比索", en_name: "Uruguayan Peso", accent_rgb: [54, 134, 204], fallback_usd_rate: 42.5 },

    // Middle East & Africa
    CurrencyInfo { code: "AED", zh_name: "阿联酋迪拉姆", en_name: "UAE Dirham", accent_rgb: [32, 146, 102], fallback_usd_rate: 3.6725 },
    CurrencyInfo { code: "SAR", zh_name: "沙特里亚尔", en_name: "Saudi Riyal", accent_rgb: [28, 138, 86], fallback_usd_rate: 3.75 },
    CurrencyInfo { code: "QAR", zh_name: "卡塔尔里亚尔", en_name: "Qatari Riyal", accent_rgb: [148, 48, 86], fallback_usd_rate: 3.64 },
    CurrencyInfo { code: "KWD", zh_name: "科威特第纳尔", en_name: "Kuwaiti Dinar", accent_rgb: [36, 138, 114], fallback_usd_rate: 0.307 },
    CurrencyInfo { code: "BHD", zh_name: "巴林第纳尔", en_name: "Bahraini Dinar", accent_rgb: [196, 56, 74], fallback_usd_rate: 0.376 },
    CurrencyInfo { code: "OMR", zh_name: "阿曼里亚尔", en_name: "Omani Rial", accent_rgb: [188, 66, 62], fallback_usd_rate: 0.385 },
    CurrencyInfo { code: "ILS", zh_name: "以色列新谢克尔", en_name: "Israeli New Shekel", accent_rgb: [46, 114, 204], fallback_usd_rate: 3.72 },
    CurrencyInfo { code: "EGP", zh_name: "埃及镑", en_name: "Egyptian Pound", accent_rgb: [188, 126, 36], fallback_usd_rate: 49.5 },
    CurrencyInfo { code: "ZAR", zh_name: "南非兰特", en_name: "South African Rand", accent_rgb: [36, 142, 106], fallback_usd_rate: 18.1 },
    CurrencyInfo { code: "NGN", zh_name: "尼日利亚奈拉", en_name: "Nigerian Naira", accent_rgb: [32, 148, 88], fallback_usd_rate: 1660.0 },
    CurrencyInfo { code: "KES", zh_name: "肯尼亚先令", en_name: "Kenyan Shilling", accent_rgb: [176, 64, 58], fallback_usd_rate: 129.0 },
    CurrencyInfo { code: "MAD", zh_name: "摩洛哥迪拉姆", en_name: "Moroccan Dirham", accent_rgb: [192, 58, 64], fallback_usd_rate: 9.95 },
    CurrencyInfo { code: "GHS", zh_name: "加纳塞地", en_name: "Ghanaian Cedi", accent_rgb: [198, 134, 28], fallback_usd_rate: 15.8 },
    CurrencyInfo { code: "TND", zh_name: "突尼斯第纳尔", en_name: "Tunisian Dinar", accent_rgb: [196, 58, 68], fallback_usd_rate: 3.15 },
];

pub fn find_currency(code: &str) -> Option<&'static CurrencyInfo> {
    CURRENCIES
        .iter()
        .find(|c| c.code.eq_ignore_ascii_case(code))
}

pub fn currency_zh_name(code: &str) -> &str {
    find_currency(code).map(|c| c.zh_name).unwrap_or(code)
}

pub fn currency_accent_rgb(code: &str) -> [u8; 3] {
    find_currency(code)
        .map(|c| c.accent_rgb)
        .unwrap_or([72, 118, 198])
}

pub fn builtin_fallback_rates() -> HashMap<String, f64> {
    let mut map = HashMap::with_capacity(CURRENCIES.len());
    for info in CURRENCIES {
        map.insert(info.code.to_owned(), info.fallback_usd_rate);
    }
    map.insert("USD".to_owned(), 1.0);
    map
}

pub fn search_currencies(query: &str) -> Vec<&'static CurrencyInfo> {
    let q = query.trim();
    if q.is_empty() {
        return CURRENCIES.iter().collect();
    }
    let q_lower = q.to_lowercase();
    CURRENCIES
        .iter()
        .filter(|c| {
            c.code.to_lowercase().contains(&q_lower)
                || c.zh_name.contains(q)
                || c.en_name.to_lowercase().contains(&q_lower)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_catalog_and_search() {
        assert!(CURRENCIES.len() >= 55);
        assert!(search_currencies("里拉").iter().any(|c| c.code == "TRY"));
        assert!(search_currencies("try").iter().any(|c| c.code == "TRY"));
        assert!(search_currencies("日元").iter().any(|c| c.code == "JPY"));
        let rates = builtin_fallback_rates();
        assert_eq!(rates.get("USD"), Some(&1.0));
        assert!(rates.contains_key("CNY"));
        assert!(rates.contains_key("TRY"));
    }
}
