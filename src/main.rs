mod tests;

struct Projeto {
    nome: String,
}

struct Empresa {
    nome: String,
    funcionarios: Vec<Funcionario>,
    projetos: Vec<Projeto>,
}

impl Empresa {
   fn adicionar_funcionarios(&mut self, funcionarios: Vec<Funcionario>) {
       self.funcionarios.extend(funcionarios);
   }

    fn adicionar_projetos(&mut self, projetos: Vec<Projeto>) {
        self.projetos.extend(projetos);
    }
}

struct Funcionario {
    nome: String,
}

fn main() {
    println!("Hello, world!");
}
