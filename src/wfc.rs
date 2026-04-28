#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dir {
	Up,
	Down,
	Left,
	Right,
}

impl Dir {
	fn diff(&self) -> (isize, isize) {
		match self {
			Dir::Up => (0, -1),
			Dir::Down => (0, 1),
			Dir::Left => (-1, 0),
			Dir::Right => (1, 0),
		}
	}

	fn get_neighbor(self, p: (usize, usize), bounds: (usize, usize)) -> Option<(usize, usize)> {
		let (dx, dy) = self.diff();
		let (w, h) = (bounds.0 as isize, bounds.1 as isize);
		let (x, y) = (p.0 as isize + dx, p.1 as isize + dy);
		if x >= 0 && x < w && y >= 0 && y < h {
			Some((x as usize, y as usize))
		} else {
			None
		}
	}

	fn opposite(self) -> Dir {
		match self {
			Dir::Up => Dir::Down,
			Dir::Down => Dir::Up,
			Dir::Left => Dir::Right,
			Dir::Right => Dir::Left,
		}
	}
}

#[derive(Debug, Clone, Copy)]
struct Cell {
	id: &'static str,
	top: bool,
	bottom: bool,
	left: bool,
	right: bool,
}

impl Cell {
	fn border(&self, dir: Dir) -> bool {
		match dir {
			Dir::Up => self.top,
			Dir::Down => self.bottom,
			Dir::Left => self.left,
			Dir::Right => self.right,
		}
	}

	fn compatible_with(&self, border: Borders) -> bool {
		border.top.map_or(true, |t| self.top == t)
			&& border.bottom.map_or(true, |b| self.bottom == b)
			&& border.left.map_or(true, |l| self.left == l)
			&& border.right.map_or(true, |r| self.right == r)
	}
}

#[derive(Debug, Clone, Copy)]
struct Borders {
	top: Option<bool>,
	bottom: Option<bool>,
	left: Option<bool>,
	right: Option<bool>,
}

impl Borders {
	fn collapsed_count(&self) -> usize {
		let mut count = 0;
		if self.top.is_some() {
			count += 1;
		}
		if self.bottom.is_some() {
			count += 1;
		}
		if self.left.is_some() {
			count += 1;
		}
		if self.right.is_some() {
			count += 1;
		}
		count
	}

	fn get_border(self, dir: Dir) -> Option<bool> {
		match dir {
			Dir::Up => self.top,
			Dir::Down => self.bottom,
			Dir::Left => self.left,
			Dir::Right => self.right,
		}
	}

	fn get_border_mut(&mut self, dir: Dir) -> &mut Option<bool> {
		match dir {
			Dir::Up => &mut self.top,
			Dir::Down => &mut self.bottom,
			Dir::Left => &mut self.left,
			Dir::Right => &mut self.right,
		}
	}
}

#[derive(Debug, Clone, Copy)]
enum Wave {
	Collapsed(Cell),
	Uncollapsed(Borders),
}

impl Wave {
	fn create_full_wave() -> Self {
		Wave::Uncollapsed(Borders {
			top: None,
			bottom: None,
			left: None,
			right: None,
		})
	}
}

#[derive(Debug)]
struct Board<const ROWS: usize, const COLS: usize> {
	cells: [[Wave; COLS]; ROWS],
}

impl<const ROWS: usize, const COLS: usize> Board<ROWS, COLS> {
	fn new() -> Self {
		Self {
			cells: core::array::from_fn(|_| core::array::from_fn(|_| Wave::create_full_wave())),
		}
	}

	fn propagate(&mut self) {
		for x in 0..COLS {
			for y in 0..ROWS {
				for dir in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
					if let Some((nx, ny)) = dir.get_neighbor((x, y), (COLS, ROWS)) {
						let n_cell = self.cells[ny][nx];
						if let Wave::Uncollapsed(ref mut b) = self.cells[y][x] {
							match n_cell {
								Wave::Uncollapsed(neighbor_borders) => {
									if let Some(nb) = neighbor_borders.get_border(dir.opposite()) {
										*b.get_border_mut(dir) = Some(nb);
									}
								}
								Wave::Collapsed(c) => {
									*b.get_border_mut(dir) = Some(c.border(dir.opposite()));
								}
							}
						}
					} else {
						if let Wave::Uncollapsed(ref mut b) = self.cells[y][x] {
							*b.get_border_mut(dir) = Some(false);
						}
					}
				}
			}
		}
	}

	fn collapse(&mut self) {
		self.propagate();
		use rand::prelude::*;
		let mut rng = rand::rng();

		loop {
			let mut most_collapsed = Vec::new();
			let mut collapsed = 0;

			for x in 0..COLS {
				for y in 0..ROWS {
					if let Wave::Uncollapsed(ref mut borders) = self.cells[y][x] {
						let curr_collapsed = borders.collapsed_count();
						if curr_collapsed > collapsed {
							collapsed = curr_collapsed;
							most_collapsed = vec![(x, y)];
						} else if curr_collapsed == collapsed {
							most_collapsed.push((x, y));
						}
					}
				}
			}

			let Some(&(x, y)) = most_collapsed.choose(&mut rng) else {
				break;
			};

			if let Wave::Uncollapsed(borders) = self.cells[y][x] {
				let potential_cells = CELLS
					.iter()
					.filter(|cell| cell.compatible_with(borders))
					.choose(&mut rng)
					.expect("empty choice");

				self.cells[y][x] = Wave::Collapsed(*potential_cells);
			}
			self.propagate();
		}
	}
}

pub fn make_wfc_grid<const R: usize, const C: usize>() {
	let mut board = Board::<R, C>::new();
	board.collapse();

	for y in 0..R {
		for x in 0..C {
			match board.cells[y][x] {
				Wave::Collapsed(cell) => print!("{}", cell.id),
				Wave::Uncollapsed(_) => unreachable!(),
			}
		}
		println!("");
	}
}

const CELLS: &[Cell] = &[
	// lone head
	Cell {
		id: ":01KNYMAM2HFY4F8N38DV4HT1CB:",
		top: false,
		bottom: false,
		left: false,
		right: false,
	},
	// up head
	Cell {
		id: ":01KNYPQW27FDS181JXK5KNAWYE:",
		top: false,
		bottom: true,
		left: false,
		right: false,
	},
	// down head
	Cell {
		id: ":01KQ84SA71NYH6DJEAZ7RSHY72:",
		top: true,
		bottom: false,
		left: false,
		right: false,
	},
	// left head
	Cell {
		id: ":01KQ84SSMJA7D30KEE8S8ZXR3D:",
		top: false,
		bottom: false,
		left: false,
		right: true,
	},
	// right head
	Cell {
		id: ":01KQ84T2YWR428YSVR6ZYBG4D7:",
		top: false,
		bottom: false,
		left: true,
		right: false,
	},
	// vertical
	Cell {
		id: ":01KNYQ1FTKWR24EFJ9JM7DHTA5:",
		top: true,
		bottom: true,
		left: false,
		right: false,
	},
	// horizontal
	Cell {
		id: ":01KNYPRE1BJYY2398PT1AZDSKF:",
		top: false,
		bottom: false,
		left: true,
		right: true,
	},
	// bottom left corner
	Cell {
		id: ":01KNYPR1VJNTK5BQN9SKP9V2SD:",
		top: true,
		bottom: false,
		left: false,
		right: true,
	},
	// bottom right corner
	Cell {
		id: ":01KNYPQPE4GA70NPVV9642JJPV:",
		top: true,
		bottom: false,
		left: true,
		right: false,
	},
	// top left corner
	Cell {
		id: ":01KNYQ1EX82TA25CPD6QRWQ6QT:",
		top: false,
		bottom: true,
		left: false,
		right: true,
	},
	// top right corner
	Cell {
		id: ":01KNYQ1D94KEZVTTCH6DTA4HKJ:",
		top: false,
		bottom: true,
		left: true,
		right: false,
	},
	// up end
	Cell {
		id: ":01KNYPR85Q5EBXYQ80R9HPVYYT:",
		top: false,
		bottom: true,
		left: false,
		right: false,
	},
	// right end
	Cell {
		id: ":01KNYPRMJ52H3ETDWJ3BW5PSR3:",
		top: false,
		bottom: false,
		left: true,
		right: false,
	},
	// left end
	Cell {
		id: ":01KNYPRV2BCN7A2MJ3GTVTA0SN:",
		top: false,
		bottom: false,
		left: false,
		right: true,
	},
	// bottom end
	Cell {
		id: ":01KNYQ1E91GM1Q2W42GR520HS5:",
		top: true,
		bottom: false,
		left: false,
		right: false,
	},
	// hub
	Cell {
		id: ":01KQ840WNX2WW2RQXK477RJXX2:",
		top: true,
		bottom: true,
		left: true,
		right: true,
	},
	// T left
	Cell {
		id: ":01KQ841JK7SB7GZKH4ZWE57RW7:",
		top: true,
		bottom: true,
		left: false,
		right: true,
	},
	// T right
	Cell {
		id: ":01KQ8422Q517K8EGPVRWA3DQVE:",
		top: true,
		bottom: true,
		left: true,
		right: false,
	},
	// T top
	Cell {
		id: ":01KQ842H1DY0VTRZXZV1SKVSPV:",
		top: false,
		bottom: true,
		left: true,
		right: true,
	},
	// T bottom
	Cell {
		id: ":01KQ8417A20Q281ZFR73P3Z0CP:",
		top: true,
		bottom: false,
		left: true,
		right: true,
	},
];
