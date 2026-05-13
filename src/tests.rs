#[cfg(test)]
mod tests {
    use crate::{Empresa, Funcionario, Projeto};
    // Enumerar testes de criação da Empresa

    // 1. Criação da empresa W
    #[test]
    fn test_criacao_empresa() {
        let empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
        };
        assert_eq!(empresa.nome, "W");
    }

    // Enumerar testes de criação de Funcionário e Inclusão na empresa

    // 2. Inclusão de funcionário na empresa
    #[test]
    fn test_inclusao_funcionario_emprese() {
        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            projetos: Vec::new(),
        };

        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
        };

        empresa.adicionar_funcionarios(vec![jose]);

        assert_eq!(empresa.funcionarios[0].nome, "Jose");
    }

    // Enumerar testes de criação de projeto e inclusão na empresa

    // 3. Inclusão de projeto na empresa
    #[test]
    fn test_inclusao_projeto_empresa() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
        };

        let projeto = Projeto {
            nome: "Projeto Secreto".to_string(),
            id: 1,
            funcionarios: Vec::new(),
        };

        empresa.adicionar_projetos(vec![projeto]);

        assert_eq!(empresa.projetos[0].nome, "Projeto Secreto");
    }

    // 4. Inclusão do funcionário da empresa em um projeto
    #[test]
    fn test_inclusao_funcionario_projeto() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
        };

        let projeto = Projeto {
            nome: "Projeto Secreto".to_string(),
            id: 1,
            funcionarios: Vec::new(),
        };
        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            projetos: Vec::new(),
        };

        empresa.adicionar_projetos(vec![projeto]);
        empresa.adicionar_funcionarios(vec![jose]);

        // Adicionando funcionário ao projeto
        empresa.adicionar_funcionario_em_projeto(1, 1);

        let funcionario_id = empresa.get_projeto(1).funcionarios[0];

        assert_eq!(empresa.get_funcionario(funcionario_id).nome, "Jose");
    }

    // 5. Cada funcionário pode trabalhar em vários projetos simultaneamente
    #[test]
    fn test_funcionario_trabalha_em_varios_projetos() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            projetos: Vec::new(),
        };

        let projeto_secreto = Projeto {
            nome: "Projeto Secreto".to_string(),
            id: 1,
            funcionarios: Vec::new(),
        };
        let projeto_normal = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 2,
            funcionarios: Vec::new(),
        };

        empresa.adicionar_funcionarios(vec![jose]);
        empresa.adicionar_projetos(vec![projeto_secreto, projeto_normal]);

        empresa.adicionar_funcionario_em_projeto(1, 1);
        empresa.adicionar_funcionario_em_projeto(1, 2);

        assert_eq!(empresa.get_funcionario(1).listar_projetos(), vec![1, 2]);
    }

    // 6. cada projeto pode ter vários funcionários
    #[test]
    fn test_projeto_tem_varios_funcionarios() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            projetos: Vec::new(),
        };
        let maria = Funcionario {
            nome: "Maria".to_string(),
            id: 2,
            projetos: Vec::new(),
        };

        let projeto_normal = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            funcionarios: Vec::new(),
        };

        empresa.adicionar_funcionarios(vec![jose, maria]);
        empresa.adicionar_projetos(vec![projeto_normal]);

        empresa.adicionar_funcionario_em_projeto(1, 1);
        empresa.adicionar_funcionario_em_projeto(2, 1);

        assert_eq!(empresa.get_projeto(1).listar_funcionarios(), vec![1, 2]);
    }

    // Incluir testes de caminhos "felizes" e "não felizes".
    // 7. Adicionar funcionario mesmo id
    #[test]
    #[should_panic]
    fn test_adicionar_funcionario_mesmo_id() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            projetos: Vec::new(),
        };
        let maria = Funcionario {
            nome: "Maria".to_string(),
            id: 1,
            projetos: Vec::new(),
        };

        empresa.adicionar_funcionarios(vec![jose, maria]);
    }

    // 8. Adicionar projeto mesmo id
    #[test]
    #[should_panic]
    fn test_adicionar_projeto_mesmo_id() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
        };

        let projeto_normal = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            funcionarios: Vec::new(),
        };
        let projeto_normal_duplicado = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            funcionarios: Vec::new(),
        };

        empresa.adicionar_projetos(vec![projeto_normal, projeto_normal_duplicado]);
    }

    // 9. Adicionar funcionario fora da empresa em projeto
    #[test]
    #[should_panic]
    fn test_adicionar_funcionario_fora_da_empresa_em_projeto() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
        };

        let projeto_normal = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            funcionarios: Vec::new(),
        };
        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            projetos: Vec::new(),
        };

        empresa.adicionar_projetos(vec![projeto_normal]);
        empresa.adicionar_funcionario_em_projeto(1, 1);
    }

    // 10. Adicionar projeto fora da empresa em funcionario
    #[test]
    #[should_panic]
    fn test_adicionar_projeto_fora_da_empresa_em_funcionario() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            projetos: Vec::new(),
        };
        let projeto_normal = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            funcionarios: Vec::new(),
        };

        empresa.adicionar_funcionarios(vec![jose]);
        empresa.adicionar_funcionario_em_projeto(1, 1);
    }

    // 11. Adicionar funcionario repetido em projeto
    #[test]
    #[should_panic]
    fn test_adicionar_funcionario_repetido_em_projeto() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            projetos: Vec::new(),
        };
        let projeto_normal = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            funcionarios: Vec::new(),
        };

        empresa.adicionar_funcionarios(vec![jose]);
        empresa.adicionar_projetos(vec![projeto_normal]);
        empresa.adicionar_funcionario_em_projeto(1, 1);
        empresa.adicionar_funcionario_em_projeto(1, 1);
    }
}
