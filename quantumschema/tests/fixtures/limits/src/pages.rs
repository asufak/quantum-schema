pub fn invoice_page(invoice: &str, pubkey: &str) -> String {
    format!(
        r#"
<html>
  <body>
    <p style="width: 500px;">{}</p>
    <p>Verify admission <a href=/account?pubkey={}>here</a></p> <!-- PLANT:url-key -->
    <p>See <a href=/list?kind={}>all</a></p> <!-- NEAR:url-not-a-key -->
  </body>
</html>
"#,
        invoice, pubkey, 1
    )
}

pub fn log_line(pubkey: &str) -> String {
    format!("admitted pubkey={}", pubkey) // NEAR:not-a-url
}

pub fn balance_link(pubkey: &str) -> String {
    String::from("/balance?pubkey=") + pubkey // PLANT:url-joined
}

pub fn fixed_link() -> &'static str {
    "/balance?pubkey=none" // NEAR:url-fixed-value
}
