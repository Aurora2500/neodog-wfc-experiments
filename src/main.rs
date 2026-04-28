mod maze;
mod wfc;

fn main() {
	println!("wfc:");
	wfc::make_wfc_grid::<6, 7>();
	println!("maze:");
	maze::make_maze::<8, 7>();
}
