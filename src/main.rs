mod tests;

struct Projeto {
    nome: String,
    id: i32,
    ocorrencias: Vec<Ocorrencia>,
}

impl Projeto {
    fn adicionar_ocorrencia(
        &mut self,
        id: i32,
        funcionario_id: i32,
        estado: &str,
        tipo: &str,
        prioridade: &str,
        resumo: &str,
    ) {
        let ocorrencia_nova = Ocorrencia {
            id,
            funcionario_id,
            estado: estado.to_string(),
            tipo: tipo.to_string(),
            prioridade: prioridade.to_string(),
            resumo: resumo.to_string(),
        };

        self.ocorrencias.push(ocorrencia_nova);
    }

    fn get_ocorrencia(&mut self, id: i32) -> &mut Ocorrencia {
        self.ocorrencias
            .iter_mut()
            .find(|o| o.id == id)
            .expect("Ocorrência não identificada")
    }

    fn ocorrencia_ja_existe(&self, id: i32) -> bool {
        self.ocorrencias.iter().any(|o| o.id == id)
    }

    fn fechar_ocorrencia(&mut self, ocorrencia_id: i32) {
        let mut ocorrencia = self.get_ocorrencia(ocorrencia_id);
        if ocorrencia.estado == "Aberta" {
            ocorrencia.estado = "Fechada".to_string();
        } else {
            panic!("A ocorrência precisa estar aberta para ser fechada")
        }
    }

    fn trocar_responsavel_ocorrencia(&mut self, ocorrencia_id: i32, novo_funcionario_id: i32) {
        let mut ocorrencia = self.get_ocorrencia(ocorrencia_id);
        if ocorrencia.estado == "Aberta" {
            ocorrencia.funcionario_id = novo_funcionario_id;
        } else {
            panic!("A ocorrência precisa estar aberta para trocar o responsável")
        }
    }

    fn trocar_prioridade_ocorrencia(&mut self, ocorrencia_id: i32, nova_prioridade: &str) {
        let mut ocorrencia = self.get_ocorrencia(ocorrencia_id);
        if ocorrencia.estado == "Aberta" {
            ocorrencia.prioridade = nova_prioridade.to_string();
        } else {
            panic!("A ocorrência precisa estar aberta para trocar a prioridade")
        }
    }

    fn verificar_ocorrencias_abertas_funcionario(&self, funcionario_id: i32) -> Vec<i32> {
        self.ocorrencias
            .iter()
            .filter(|o| o.funcionario_id == funcionario_id && o.estado == "Aberta")
            .map(|o| o.id)
            .collect()
    }
}

struct Empresa {
    nome: String,
    funcionarios: Vec<Funcionario>,
    projetos: Vec<Projeto>,
    alocacoes: Vec<(i32, i32)>,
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
        self.projetos
            .iter_mut()
            .find(|p| p.id == id)
            .expect("Projeto não identificado")
    }

    fn get_funcionario(&mut self, id: i32) -> &mut Funcionario {
        self.funcionarios
            .iter_mut()
            .find(|f| f.id == id)
            .expect("Funcionário não identificado")
    }

    fn adicionar_funcionario_em_projeto(&mut self, funcionario_id: i32, projeto_id: i32) {
        if !self.funcionarios.iter().any(|f| f.id == funcionario_id) {
            panic!("Funcionário {} não existe", funcionario_id);
        }
        if !self.projetos.iter().any(|p| p.id == projeto_id) {
            panic!("Projeto {} não existe", projeto_id);
        }

        let alocacao = (funcionario_id, projeto_id);
        if self.alocacoes.contains(&alocacao) {
            panic!(
                "Funcionário {} já está no projeto {}",
                funcionario_id, projeto_id
            );
        }
        self.alocacoes.push(alocacao);
    }

    fn listar_funcionarios_de_projeto(&self, projeto_id: i32) -> Vec<i32> {
        self.alocacoes
            .iter()
            .filter(|(_, p)| *p == projeto_id)
            .map(|(f, _)| *f)
            .collect()
    }

    fn listar_projetos_de_funcionario(&self, funcionario_id: i32) -> Vec<i32> {
        self.alocacoes
            .iter()
            .filter(|(f, _)| *f == funcionario_id)
            .map(|(_, p)| *p)
            .collect()
    }

    fn adicionar_ocorrencia(
        &mut self,
        id: i32,
        funcionario_id: i32,
        projeto_id: i32,
        estado: &str,
        tipo: &str,
        prioridade: &str,
        resumo: &str,
    ) {
        if self.filtrar_entrada_ocorrencia(estado, tipo, prioridade, resumo) {
            if self
                .get_projeto(projeto_id)
                .verificar_ocorrencias_abertas_funcionario(funcionario_id)
                .len()
                < 10
            {
                if self
                    .listar_funcionarios_de_projeto(projeto_id)
                    .contains(&funcionario_id)
                {
                    if !self.get_projeto(projeto_id).ocorrencia_ja_existe(id) {
                        self.get_projeto(projeto_id).adicionar_ocorrencia(
                            id,
                            funcionario_id,
                            estado,
                            tipo,
                            prioridade,
                            resumo,
                        );
                        self.get_funcionario(funcionario_id).ocorrencias_id.push(id);
                    } else {
                        panic!("Ocorrências devem ter ids únicos")
                    }
                } else {
                    panic!("Funcionário não está no projeto")
                }
            } else {
                panic!("Funcionário com muitas ocorrencias associadas")
            }
        } else {
            panic!("Entrada inválida")
        }
    }

    fn filtrar_entrada_ocorrencia(
        &self,
        estado: &str,
        tipo: &str,
        prioridade: &str,
        resumo: &str,
    ) -> bool {
        match (estado, tipo, prioridade) {
            (
                "Aberta" | "Fechada",
                "Tarefa" | "Bug" | "Refatoração",
                "Alta" | "Media" | "Baixa",
            ) if !resumo.trim().is_empty() => true,
            _ => false,
        }
    }
}

struct Funcionario {
    nome: String,
    id: i32,
    ocorrencias_id: Vec<i32>,
}

struct Ocorrencia {
    id: i32,
    funcionario_id: i32,
    estado: String,
    tipo: String,
    prioridade: String,
    resumo: String,
}
