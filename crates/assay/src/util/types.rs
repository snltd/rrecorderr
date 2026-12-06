#[derive(Debug)]
pub(crate) struct RecordToAssay {
    pub(crate) id: i32,
    pub(crate) d_uri: Option<String>,
    pub(crate) title: Option<String>,
}

pub enum PossibleValues {
    VgPlusValue(i32),
    CheapestUk(i32),
    CheapestWorld(i32),
}
