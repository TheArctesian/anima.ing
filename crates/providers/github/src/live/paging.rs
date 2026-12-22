pub(super) fn query(page: &str) -> [(&'static str, &str); 2] {
    [("per_page", "100"), ("page", page)]
}

/// The page number of the link with this `rel`, or `None` when the header has none.
/// Only the number is taken: the hub never follows a URL from the header.
pub(crate) fn related_page(link_header: &str, relation: &str) -> Option<u32> {
    let expected = format!("rel=\"{relation}\"");
    link_header.split(',').find_map(|link| {
        let (target, parameters) = link.split_once(';')?;
        let is_related = parameters
            .split(';')
            .any(|parameter| parameter.replace(' ', "") == expected);
        if !is_related {
            return None;
        }
        let url = target.trim().strip_prefix('<')?.strip_suffix('>')?;
        let (_, query) = url.split_once('?')?;
        query
            .split('&')
            .find_map(|pair| pair.strip_prefix("page="))
            .and_then(|number| number.parse::<u32>().ok())
            .filter(|number| *number >= 1)
    })
}
