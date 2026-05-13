#[cfg(test)]
mod tests {
    use crate::{Empresa, Funcionario, Projeto};
    // Enumerar testes de criação da Empresa

    // 1. Criação da empresa W
    #[test]
    fn test_criacao_empresa() {
        let empresa = Empresa { nome: "W".to_string(), funcionarios: Vec::new(), projetos: Vec::new() };
        assert_eq!(empresa.nome, "W");
    }

    // Enumerar testes de criação de Funcionário e Inclusão na empresa

    // 2. Inclusão de funcionário na empresa
    #[test]
    fn test_inclusao_funcionario_emprese() {
        let jose = Funcionario { nome: "Jose".to_string(), id: 1, projetos: Vec::new() };

        let mut empresa = Empresa { nome: "W".to_string(), funcionarios: Vec::new(), projetos: Vec::new() };

        empresa.adicionar_funcionarios(vec![jose]);

        assert_eq!(empresa.funcionarios[0].nome, "Jose");
    }

    // Enumerar testes de criação de projeto e inclusão na empresa

    // 3. Inclusão de projeto na empresa
    #[test]
    fn test_inclusao_projeto_empresa() {
        let mut empresa = Empresa { nome: "W".to_string(), funcionarios: Vec::new(), projetos: Vec::new()};

        let projeto = Projeto {nome: "Projeto Secreto".to_string(), id: 1, funcionarios: Vec::new()};

        empresa.adicionar_projetos(vec![projeto]);

        assert_eq!(empresa.projetos[0].nome, "Projeto Secreto");
    }


    // 4. Inclusão do funcionário da empresa em um projeto
    #[test]
    fn test_inclusao_funcionario_projeto() {
        let mut empresa = Empresa {nome: "W".to_string(), funcionarios: Vec::new(), projetos: Vec::new()};

        let projeto = Projeto {nome: "Projeto Secreto".to_string(), id: 1, funcionarios: Vec::new()};
        let jose = Funcionario {nome: "Jose".to_string(), id: 1, projetos: Vec::new()};

        empresa.adicionar_projetos(vec![projeto]);
        empresa.adicionar_funcionarios(vec![jose]);

        // Adicionando funcionário ao projeto
        empresa.get_projeto(1).adicionar_funcionario(1);

        let funcionario_id = empresa.get_projeto(1).funcionarios[0];

        assert_eq!(empresa.get_funcionario(funcionario_id).nome, "Jose");
    }
}