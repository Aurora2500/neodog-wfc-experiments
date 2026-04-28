use rand::{
	rngs::ThreadRng,
	seq::{IteratorRandom, SliceRandom},
};

pub fn make_maze<const R: usize, const C: usize>() {
	let mut board = Board::<R, C>::new();
	board.generate((0, 0));

	for row in &board.cells {
		for cell in row {
			if !cell.visited {
				unreachable!("not visited")
			}
			let set = if cell.end { GOAL } else { PATH };
			let c = set
				.iter()
				.filter(|&&c| {
					c.top == cell.walls[0]
						&& c.left == cell.walls[1]
						&& c.bottom == cell.walls[2]
						&& c.right == cell.walls[3]
				})
				.next()
				.unwrap();
			print!("{}", c.id);
		}
		println!("");
	}
}

struct Board<const R: usize, const C: usize> {
	cells: [[MazeCell; C]; R],
}

impl<const R: usize, const C: usize> Board<R, C> {
	fn new() -> Self {
		Self {
			cells: [[MazeCell::new(); C]; R],
		}
	}

	fn generate(&mut self, start: (usize, usize)) {
		let mut rng = rand::rng();
		self.cells[start.0][start.1].visited = true;
		self.cells[start.0][start.1].end = true;
		let (start_dir, next) = DIRS
			.iter()
			.filter_map(|d| self.bump(start, *d).map(|s| (*d, s)))
			.choose(&mut rng)
			.unwrap();

		self.cells[start.0][start.1].walls[start_dir as usize] = true;
		self.cells[next.0][next.1].walls[(start_dir as usize + 2) % 4] = true;
		self.visit(&mut rng, next, true);
	}

	fn is_visited(&self, pos: (usize, usize)) -> bool {
		self.cells[pos.0][pos.1].visited
	}

	fn bump(&self, pos: (usize, usize), dir: Dir) -> Option<(usize, usize)> {
		match dir {
			Dir::Up => {
				if pos.0 > 0 {
					Some((pos.0 - 1, pos.1))
				} else {
					None
				}
			}
			Dir::Down => {
				if pos.0 < R - 1 {
					Some((pos.0 + 1, pos.1))
				} else {
					None
				}
			}
			Dir::Left => {
				if pos.1 > 0 {
					Some((pos.0, pos.1 - 1))
				} else {
					None
				}
			}
			Dir::Right => {
				if pos.1 < C - 1 {
					Some((pos.0, pos.1 + 1))
				} else {
					None
				}
			}
		}
	}

	fn visit(&mut self, rng: &mut ThreadRng, pos: (usize, usize), goal: bool) {
		self.cells[pos.0][pos.1].visited = true;
		let mut is_dead_end = true;
		let mut continue_goal = goal;
		let mut rand_dirs = DIRS;
		rand_dirs.shuffle(rng);
		for dir in rand_dirs {
			if let Some(next) = self.bump(pos, dir)
				&& !self.is_visited(next)
			{
				self.visit(rng, next, continue_goal);
				continue_goal = false;
				is_dead_end = false;
				self.cells[pos.0][pos.1].walls[dir as usize] = true;
				self.cells[next.0][next.1].walls[(dir as usize + 2) % 4] = true;
			}
		}
		if is_dead_end && goal {
			self.cells[pos.0][pos.1].end = true;
		}
	}
}

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
enum Dir {
	Up,
	Left,
	Down,
	Right,
}

const DIRS: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

#[derive(Debug, Clone, Copy)]
struct MazeCell {
	visited: bool,
	end: bool,
	walls: [bool; 4],
}

impl MazeCell {
	fn new() -> Self {
		Self {
			visited: false,
			end: false,
			walls: [false; 4],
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

const GOAL: &[Cell] = &[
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
];

const PATH: &[Cell] = &[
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
