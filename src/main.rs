mod tests;

struct Empresa {
    nome: String,
    funcionarios: Vec<Funcionario>,
}

impl Empresa {
   fn adicionar_funcionarios(&mut self, funcionarios: Vec<Funcionario>) {
       self.funcionarios.extend(funcionarios);
   }
}

struct Funcionario {
    nome: String,
}

fn main() {
    println!("Hello, world!");
}
