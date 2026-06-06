// mochou-p/webuild/crates/webuild/src/attribute.rs

pub(super) struct Attribute {
    pub(super) name:  &'static str,
    pub(super) value: Box<dyn AttributeValue>
}

impl Clone for Attribute {
    fn clone(&self) -> Self {
        Self { name: self.name, value: self.value.box_clone() }
    }
}

pub trait AttributeValue {
    fn      html(&self) -> String;
    fn box_clone(&self) -> Box<dyn AttributeValue>;
}

impl AttributeValue for () {
    fn      html(&self) -> String                  { String::new(  ) }
    fn box_clone(&self) -> Box<dyn AttributeValue> { Box   ::new(()) }
}

impl AttributeValue for usize {
    fn      html(&self) -> String                  { format!("={self}") }
    fn box_clone(&self) -> Box<dyn AttributeValue> { Box::new(*self)    }
}

impl AttributeValue for &'static str {
    fn html(&self) -> String {
        if *self == "" {
            String::new()
        } else {
            format!("=\"{self}\"")
        }
    }

    fn box_clone(&self) -> Box<dyn AttributeValue> {
        Box::new(*self)
    }
}

