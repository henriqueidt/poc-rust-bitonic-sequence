use poc_rust_bitonic_sequence::bitonicArray;

#[test]
fn firstUseCase() {
  let result = bitonicArray(5, 3, 10);
  assert_eq!(result, [9, 10, 9, 8, 7]);
}

#[test]
fn secondUseCase() {
  let result = bitonicArray(7, 2, 5);
  assert_eq!(result, [2, 3, 4, 5, 4, 3, 2]);
}