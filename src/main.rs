mod tests;

struct Projeto {
    nome: String,
    id: i32,
    funcionarios: Vec<i32>,
}

impl Projeto {
    fn adicionar_funcionario(&mut self, id: i32) {
        if self.funcionarios.contains(&id) {
            panic!("Funcionário com id {} já existe", id);
        }
        self.funcionarios.push(id);
    }

    fn listar_funcionarios(&self) -> Vec<i32> {
        self.funcionarios.clone()
    }
}

struct Empresa {
    nome: String,
    funcionarios: Vec<Funcionario>,
    projetos: Vec<Projeto>,
}

impl Empresa {
    fn adicionar_funcionarios(&mut self, funcionarios: Vec<Funcionario>) {
        for funcionario in funcionarios {
            if !self.funcionarios.iter().any(|f| f.id == funcionario.id) {
                self.funcionarios.push(funcionario);
            } else {
                panic!("Funcionário com id {} já existe", funcionario.id);
            }
        }
    }

    fn adicionar_projetos(&mut self, projetos: Vec<Projeto>) {
        for projeto in projetos {
            if !self.projetos.iter().any(|p| p.id == projeto.id) {
                self.projetos.push(projeto);
            } else {
                panic!("Projeto com id {} já existe", projeto.id);
            }
        }
    }

    fn get_projeto(&mut self, id: i32) -> &mut Projeto {
        self.projetos.iter_mut().find(|p| p.id == id).unwrap()
    }

    fn get_funcionario(&mut self, id: i32) -> &mut Funcionario {
        self.funcionarios.iter_mut().find(|f| f.id == id).unwrap()
    }

    fn adicionar_funcionario_em_projeto(&mut self, funcionario_id: i32, projeto_id: i32) {
        let funcionario = self.get_funcionario(funcionario_id);
        funcionario.adicionar_projeto(projeto_id);

        let projeto = self.get_projeto(projeto_id);
        projeto.adicionar_funcionario(funcionario_id);
    }
}

struct Funcionario {
    nome: String,
    id: i32,
    projetos: Vec<i32>,
}

impl Funcionario {
    fn adicionar_projeto(&mut self, id: i32) {
        if self.projetos.contains(&id) {
            panic!("Projeto com id {} já existe", id);
        }
        self.projetos.push(id);
    }

    fn listar_projetos(&self) -> Vec<i32> {
        self.projetos.clone()
    }
}

fn main() {
    println!("Hello, world!");
}
