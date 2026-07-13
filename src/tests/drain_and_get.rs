use crate::DrainExt;

#[derive(Debug, Default, Clone)]
struct Element {
    pub children: Vec<Element>,
}

#[test]
pub fn drain_and_get() {
    let mut vec = vec![Element::default(); 5];

	{
		let mut drain_and_elem = vec.drain_and_elem(0, 1..vec.len());
		let (drain, elem) = drain_and_elem.get();

		elem.children.extend(drain);
	}

	assert_eq!(vec[0].children.len(), 4);
}