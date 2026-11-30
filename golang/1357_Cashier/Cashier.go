// Package main ...
package main

type Cashier struct {
	price    map[int]int
	n        int
	discount int
	customId int
}

func Constructor(n int, discount int, products []int, prices []int) Cashier {
	priceMap := make(map[int]int)
	for i := 0; i < len(products); i++ {
		priceMap[products[i]] = prices[i]
	}

	return Cashier{
		price:    priceMap,
		n:        n,
		discount: discount,
		customId: 0,
	}
}

func (this *Cashier) GetBill(product []int, amount []int) float64 {
	this.customId++
	payment := 0.0

	for i := 0; i < len(product); i++ {
		payment += float64(this.price[product[i]] * amount[i])
	}

	if this.customId%this.n == 0 {
		payment -= payment * float64(this.discount) / 100.0
	}

	return payment
}

func main() {
	cashier := Constructor(3, 50, []int{1, 2, 3, 4, 5, 6, 7}, []int{100, 200, 300, 400, 300, 200, 100})
	cashier.GetBill([]int{1, 2}, []int{1, 2})                                  // 返回 500.0, 账单金额为 = 1 * 100 + 2 * 200 = 500.
	cashier.GetBill([]int{3, 7}, []int{10, 10})                                // 返回 4000.0
	cashier.GetBill([]int{1, 2, 3, 4, 5, 6, 7}, []int{1, 1, 1, 1, 1, 1, 1})    // 返回 800.0 ，账单原本为 1600.0 ，但由于该顾客是第三位顾客，他将得到 50% 的折扣，所以实际金额为 1600 - 1600 * (50 / 100) = 800 。
	cashier.GetBill([]int{4}, []int{10})                                       // 返回 4000.0
	cashier.GetBill([]int{7, 3}, []int{10, 10})                                // 返回 4000.0
	cashier.GetBill([]int{7, 5, 3, 1, 6, 4, 2}, []int{10, 10, 10, 9, 9, 9, 7}) // 返回 7350.0 ，账单原本为 14700.0 ，但由于系统计数再次达到三，该顾客将得到 50% 的折扣，实际金额为 7350.0 。
	cashier.GetBill([]int{2, 3, 5}, []int{5, 3, 2})                            // 返回 2500.0
}
