; Task list markers
(task_list_marker_checked) @boolean
(task_list_marker_unchecked) @punctuation.special

; Markdown tables
(pipe_table_header) @title
(pipe_table_delimiter_row) @punctuation.special

(pipe_table_header "|" @punctuation.delimiter)
(pipe_table_row "|" @punctuation.delimiter)

; Code fence language identifier
(info_string) @keyword

; HTML blocks
(html_block) @tag

; Link reference definitions
(link_reference_definition
    (link_label) @link_text)

(link_reference_definition
    (link_destination) @link_uri)
