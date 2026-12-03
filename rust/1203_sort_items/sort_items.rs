struct Solution;

use std::collections::VecDeque;

impl Solution {
    pub fn sort_items(
        n: i32,
        m: i32,
        mut group: Vec<i32>,
        before_items: Vec<Vec<i32>>,
    ) -> Vec<i32> {
        let n = n as usize;
        let m = m as usize;
        let mut group_item: Vec<Vec<i32>> = vec![Vec::new(); n + m];

        // 组间和组内依赖图
        let mut group_graph: Vec<Vec<i32>> = vec![Vec::new(); n + m];
        let mut item_graph: Vec<Vec<i32>> = vec![Vec::new(); n];

        // 组间和组内入度数组
        let mut group_degree: Vec<i32> = vec![0; n + m];
        let mut item_degree: Vec<i32> = vec![0; n];

        let id: Vec<i32> = (0..(n + m) as i32).collect();

        let mut left_id = m as i32;
        // 给未分配的 item 分配一个 groupId
        for i in 0..n {
            if group[i] == -1 {
                group[i] = left_id;
                left_id += 1;
            }
            group_item[group[i] as usize].push(i as i32);
        }

        // 依赖关系建图
        for i in 0..n {
            let cur_group_id = group[i];
            for &item in &before_items[i] {
                let before_group_id = group[item as usize];
                if before_group_id == cur_group_id {
                    item_degree[i] += 1;
                    item_graph[item as usize].push(i as i32);
                } else {
                    group_degree[cur_group_id as usize] += 1;
                    group_graph[before_group_id as usize].push(cur_group_id);
                }
            }
        }

        fn top_sort(deg: &mut [i32], graph: &Vec<Vec<i32>>, items: &Vec<i32>) -> Vec<i32> {
            let mut queue: VecDeque<i32> = VecDeque::new();
            for &item in items {
                if deg[item as usize] == 0 {
                    queue.push_back(item);
                }
            }
            let mut res: Vec<i32> = Vec::new();
            while let Some(u) = queue.pop_front() {
                res.push(u);
                for &v in &graph[u as usize] {
                    deg[v as usize] -= 1;
                    if deg[v as usize] == 0 {
                        queue.push_back(v);
                    }
                }
            }
            if res.len() == items.len() {
                res
            } else {
                Vec::new()
            }
        }

        // 组间拓扑关系排序
        let group_top_sort = top_sort(&mut group_degree, &group_graph, &id);
        if group_top_sort.is_empty() {
            return Vec::new();
        }

        let mut ans: Vec<i32> = Vec::new();
        // 组内拓扑关系排序
        for cur_group_id in group_top_sort {
            let size = group_item[cur_group_id as usize].len();
            if size == 0 {
                continue;
            }
            let res = top_sort(
                &mut item_degree,
                &item_graph,
                &group_item[cur_group_id as usize],
            );
            if res.is_empty() {
                return Vec::new();
            }
            ans.extend(res);
        }

        ans
    }
}

fn main() {
    let tests = vec![
        (
            8,
            2,
            vec![-1, -1, 1, 0, 0, 1, 0, -1],
            vec![
                vec![],
                vec![6],
                vec![5],
                vec![6],
                vec![3, 6],
                vec![],
                vec![],
                vec![],
            ],
            vec![6, 3, 4, 1, 5, 2, 0, 7],
        ),
        (
            8,
            2,
            vec![-1, -1, 1, 0, 0, 1, 0, -1],
            vec![
                vec![],
                vec![6],
                vec![5],
                vec![6],
                vec![3],
                vec![],
                vec![4],
                vec![],
            ],
            vec![],
        ),
    ];

    for (n, m, group, before_items, expected) in tests {
        assert_eq!(Solution::sort_items(n, m, group, before_items), expected);
    }
}
