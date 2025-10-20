struct Account{
    balance:f64,
}

impl Account{
    fn show_balance(&self){
        println!("Balance: ${}",self.balance);
    }
    fn deposit(&mut self,amount:f64){
        self.balance+=amount;
    }
}

fn main(){
    let mut acc=Account{balance:1000.0};
    acc.show_balance();
    acc.deposit(500.0);
    acc.show_balance();
}