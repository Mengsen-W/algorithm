struct Solution;

use std::collections::HashMap;

struct Cashier {
    price: HashMap<i32, i32>,
    n: i32,
    discount: i32,
    custom_id: i32,
}

impl Cashier {
    fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        let mut price_map = HashMap::new();
        for i in 0..products.len() {
            price_map.insert(products[i], prices[i]);
        }

        Cashier {
            price: price_map,
            n,
            discount,
            custom_id: 0,
        }
    }

    fn get_bill(&mut self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
        self.custom_id += 1;
        let mut payment = 0.0;

        for i in 0..product.len() {
            let price = self.price.get(&product[i]).unwrap_or(&0);
            payment += (*price as f64) * (amount[i] as f64);
        }

        if self.custom_id % self.n == 0 {
            payment -= payment * (self.discount as f64) / 100.0;
        }

        payment
    }
}

fn main() {
    let cashier = Cashier::new(
        3,
        50,
        vec![1, 2, 3, 4, 5, 6, 7],
        vec![100, 200, 300, 400, 300, 200, 100],
    );
    cashier.get_bill(vec![1, 2], vec![1, 2]); // 返回 500.0, 账单金额为 = 1 * 100 + 2 * 200 = 500.
    cashier.get_bill(vec![3, 7], vec![10, 10]); // 返回 4000.0
    cashier.get_bill(vec![1, 2, 3, 4, 5, 6, 7], vec![1, 1, 1, 1, 1, 1, 1]); // 返回 800.0 ，账单原本为 1600.0 ，但由于该顾客是第三位顾客，他将得到 50% 的折扣，所以实际金额为 1600 - 1600 * (50 / 100) = 800 。
    cashier.get_bill(vec![4], vec![10]); // 返回 4000.0
    cashier.get_bill(vec![7, 3], vec![10, 10]); // 返回 4000.0
    cashier.get_bill(vec![7, 5, 3, 1, 6, 4, 2], vec![10, 10, 10, 9, 9, 9, 7]); // 返回 7350.0 ，账单原本为 14700.0 ，但由于系统计数再次达到三，该顾客将得到 50% 的折扣，实际金额为 7350.0 。
    cashier.get_bill(vec![2, 3, 5], vec![5, 3, 2]); // 返回 2500.0
}
