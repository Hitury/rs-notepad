; Strikethrough
(strikethrough) @comment

; Inline HTML
(html_tag) @tag

; Escaped characters
(backslash_escape) @string.escape

; HTML entities
(entity_reference) @constant
(numeric_character_reference) @constant

; Email autolinks
(email_autolink) @link_uri

; Link titles
(link_title) @string

; Inline links
(inline_link
    "[" @punctuation.bracket
    "]" @punctuation.bracket)

(inline_link
    "(" @punctuation.bracket
    ")" @punctuation.bracket)

; Images
(image
    "!" @punctuation.special
    "[" @punctuation.bracket
    "]" @punctuation.bracket)

(image
    "(" @punctuation.bracket
    ")" @punctuation.bracket)
