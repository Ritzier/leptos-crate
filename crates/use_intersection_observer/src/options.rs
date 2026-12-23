use crate::element_source::ElementSource;

pub struct UseIntersectionObserverOptions<Els>
where
    Els: ElementSource,
{
    pub immediate: bool,
    pub root: Option<Els>,
    pub root_margin: String,
    pub thresholds: Vec<f64>,
}

impl<El: ElementSource> Default for UseIntersectionObserverOptions<El> {
    fn default() -> Self {
        Self {
            immediate: true,
            root: None,
            root_margin: "0px".to_string(),
            thresholds: vec![0.0],
        }
    }
}
