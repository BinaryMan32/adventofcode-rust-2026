use advent_of_code::{Named, Runner, create_runner, named, read_input};
use itertools::Itertools;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, hash_map::Entry},
    iter::{self},
    ops::{Add, Sub},
    str::Lines,
};

type NodeId = u16;

fn parse_graph(input: Lines) -> HashMap<NodeId, HashSet<NodeId>> {
    let mut graph = HashMap::new();
    for line in input {
        let (a, bs) = line.split_once("-").unwrap();
        let a = a.parse().unwrap();
        for b in bs.split(",") {
            let b = b.parse().unwrap();
            graph.entry(a).or_insert_with(HashSet::new).insert(b);
            graph.entry(b).or_insert_with(HashSet::new).insert(a);
        }
    }
    graph
}

fn find_corners(graph: &HashMap<NodeId, HashSet<NodeId>>) -> Vec<NodeId> {
    graph
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&node, _)| node)
        .sorted()
        .collect()
}

fn single_source_shortest_path(
    graph: &HashMap<NodeId, HashSet<NodeId>>,
    start: NodeId,
) -> HashMap<NodeId, usize> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = BinaryHeap::<(Reverse<usize>, NodeId)>::from([(Reverse(0), start)]);

    while let Some((_, node)) = queue.pop() {
        let distance = *distances.get(&node).unwrap() + 1;
        for &neighbor in graph.get(&node).unwrap_or(&HashSet::new()) {
            if let Entry::Vacant(e) = distances.entry(neighbor) {
                e.insert(distance);
                queue.push((Reverse(distance), neighbor));
            }
        }
    }

    distances
}

fn part1(input: Lines) -> String {
    let graph = parse_graph(input);
    let corners = find_corners(&graph);
    assert_eq!(corners.len(), 4);
    corners
        .into_iter()
        .map(|c| single_source_shortest_path(&graph, c))
        .reduce(|mut distances, d| {
            distances
                .iter_mut()
                .for_each(|(k, v)| *v = (*v).min(*d.get(k).unwrap()));
            distances
        })
        .expect("corners not empty")
        .into_iter()
        .max_by_key(|(_, distance)| *distance)
        .expect("distance not empty")
        .0
        .to_string()
}

fn next_edge_node(
    graph: &HashMap<NodeId, HashSet<NodeId>>,
    node: NodeId,
    exclude: NodeId,
) -> Option<NodeId> {
    graph[&node]
        .iter()
        .filter_map(|&n| {
            if n != exclude && graph[&n].len() <= 3 {
                Some(n)
            } else {
                None
            }
        })
        .next()
}

fn get_edge(
    graph: &HashMap<NodeId, HashSet<NodeId>>,
    corner: NodeId,
    start: NodeId,
) -> Vec<NodeId> {
    iter::once(corner)
        .chain(
            iter::successors(Some((corner, start)), |&(prev, node)| {
                if graph[&node].len() == 3 {
                    let next = next_edge_node(graph, node, prev).expect("edge neighbor");
                    Some((node, next))
                } else {
                    None
                }
            })
            .map(|(_prev, node)| node),
        )
        .collect_vec()
}

fn graph_to_grid(graph: &HashMap<NodeId, HashSet<NodeId>>) -> Vec<Vec<NodeId>> {
    let corners = find_corners(graph);
    let start_corner = corners[0];
    let start_edges = graph[&start_corner].iter().copied().collect_vec();
    let first_row = get_edge(graph, start_corner, start_edges[0]);
    let first_col = get_edge(graph, start_corner, start_edges[1]);
    first_col[1..]
        .iter()
        .fold(vec![first_row], |mut rows, &start| {
            let new_row = rows.last().unwrap().iter().tuple_windows().fold(
                vec![start],
                |mut row, (&ignore, &a)| {
                    let b = *row.last().unwrap();
                    row.push(
                        graph[&a]
                            .intersection(&graph[&b])
                            .find(|&&n| n != ignore)
                            .copied()
                            .unwrap(),
                    );
                    row
                },
            );
            rows.push(new_row);
            rows
        })
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    x: i16,
    y: i16,
}

impl Add for Point {
    type Output = Point;

    fn add(self, rhs: Self) -> Self::Output {
        Point {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Point {
    type Output = Point;

    fn sub(self, rhs: Self) -> Self::Output {
        Point {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

impl Point {
    fn new(x: i16, y: i16) -> Self {
        Point { x, y }
    }
}

fn grid_find(grid: &[Vec<NodeId>], id: NodeId) -> Option<Point> {
    grid.iter().enumerate().find_map(|(y, row)| {
        row.iter()
            .position(|&node| node == id)
            .map(|x| Point::new(x as i16, y as i16))
    })
}

#[derive(Clone, Copy)]
enum Rotation {
    Rot0,
    Rot90,
    Rot180,
    Rot270,
}

const ALL_ROTATIONS: [Rotation; 4] = [
    Rotation::Rot0,
    Rotation::Rot90,
    Rotation::Rot180,
    Rotation::Rot270,
];

impl Rotation {
    fn rotate(&self, point: Point) -> Point {
        match self {
            Rotation::Rot0 => point,
            Rotation::Rot90 => Point {
                x: -point.y,
                y: point.x,
            },
            Rotation::Rot180 => Point {
                x: -point.x,
                y: -point.y,
            },
            Rotation::Rot270 => Point {
                x: point.y,
                y: -point.x,
            },
        }
    }
}

struct Transformation {
    from_origin: Point,
    rotation: Rotation,
    flip: bool,
    to_origin: Point,
}

impl Transformation {
    fn new(from_origin: Point, to_origin: Point) -> Self {
        let rotation = Rotation::Rot0;
        let flip = false;
        Transformation {
            from_origin,
            rotation,
            flip,
            to_origin,
        }
    }

    fn with_rotation(&self, rotation: Rotation) -> Self {
        Transformation { rotation, ..*self }
    }

    fn with_flip(&self, flip: bool) -> Self {
        Transformation { flip, ..*self }
    }

    fn transform(&self, point: Point) -> Point {
        let point = point - self.from_origin;
        let rotated = self.rotation.rotate(point);
        let flipped = if self.flip {
            Point {
                x: -rotated.x,
                y: rotated.y,
            }
        } else {
            rotated
        };
        flipped + self.to_origin
    }
}

fn find_transformation(from_points: [Point; 3], to_points: [Point; 3]) -> Option<Transformation> {
    let base_transformation = Transformation::new(from_points[0], to_points[0]);
    ALL_ROTATIONS
        .iter()
        .flat_map(|&rotation| {
            [false, true].map(|flip| base_transformation.with_rotation(rotation).with_flip(flip))
        })
        .find(|transformation| {
            from_points
                .iter()
                .zip(to_points.iter())
                .all(|(from, to)| transformation.transform(*from) == *to)
        })
}

fn part2_points(input: Lines, ref_points: [(NodeId, Point); 3], answer: NodeId) -> Option<Point> {
    let graph = parse_graph(input);
    let grid = graph_to_grid(&graph);
    let grid_points = ref_points.map(|(id, _)| grid_find(&grid, id).expect("reference node"));
    let ref_points = ref_points.map(|(_, point)| point);
    find_transformation(grid_points, ref_points)
        .map(|t| t.transform(grid_find(&grid, answer).expect("answer node")))
}

fn part2(input: Lines) -> String {
    let reference_points = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    part2_points(
        input,
        reference_points.map(|(id, (x, y))| (id, Point::new(x, y))),
        2026,
    )
    .expect("point")
    .to_string()
}

fn main() {
    let input = &read_input!();
    let runner: &Runner = create_runner!();
    runner.run(named!(part1), input);
    runner.run(named!(part2), input);
}

#[cfg(test)]
mod tests {
    use super::*;
    use advent_of_code::verify;

    #[test]
    fn example() {
        let input = include_str!("example.txt");
        verify!(part1, input, "6");

        /*
         * 4--9--2
         * |  |  |
         * 1--6--5
         * |  |  |
         * 3--8--7
         *
         * Coords:
         * - ID 1: 0,1
         * - ID 2: 2,0
         * - ID 3: 0,2
         *
         * Specified coords:
         * - ID 1: 11,20
         * - ID 2: 10,22
         * - ID 3: 12,20
         *
         * Expected:
         * - light with ID 7 would end up at coordinates 12,22
         */
        let reference_points = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        assert_eq!(
            part2_points(
                input.lines(),
                reference_points.map(|(id, (x, y))| (id, Point::new(x, y))),
                7
            ),
            Some(Point::new(12, 22))
        );
    }
}
