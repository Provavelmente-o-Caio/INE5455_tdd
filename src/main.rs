mod tests;

struct Projeto {
    nome: String,
    id: i32,
    funcionarios: Vec<i32>,
}

impl Projeto {
    fn adicionar_funcionario(&mut self, id: i32) {
        self.funcionarios.push(id);
    }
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

    fn get_projeto(&mut self, id: i32) -> &mut Projeto {
        self.projetos.iter_mut().find(|p| p.id == id).unwrap()
    }

    fn get_funcionario(&mut self, id: i32) -> &mut Funcionario {
        self.funcionarios.iter_mut().find(|f| f.id == id).unwrap()
    }
}

struct Funcionario {
    nome: String,
    id: i32,
    projetos: Vec<i32>,
}

fn main() {
    println!("Hello, world!");
}
