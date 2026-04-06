pub fn executar() {
    println!("exercicio 5:");
    ex5_calculadora_rpn();

    println!("\nexercicio 6:");
    ex6_historico_navegacao();

    println!("\nexercicio 7:");
    ex7_desfazer_refazer();

    println!("\nexercicio 8:");
    ex8_simbolos_balanceados();

    println!("\nexercicio 9:");
    ex9_stack_min();
}

// exercicio 5
pub fn ex5_calculadora_rpn() {
    let expressao = "3 4 + 2 *";
    let mut pilha: Vec<f64> = Vec::new();

    for token in expressao.split_whitespace() {
        match token {
            "+" | "-" | "*" | "/" => {
                let b = pilha.pop().unwrap();
                let a = pilha.pop().unwrap();

                let resultado = match token {
                    "+" => a + b,
                    "-" => a - b,
                    "*" => a * b,
                    "/" => a / b,
                    _ => 0.0,
                };

                pilha.push(resultado);
            }
            _ => {
                let numero: f64 = token.parse().unwrap();
                pilha.push(numero);
            }
        }
    }

    // complexidade: o(n), percorre os tokens uma vez
    println!("resultado da expressao '{}': {}", expressao, pilha[0]);
}

// exercicio 6
pub fn ex6_historico_navegacao() {
    let mut historico_back: Vec<String> = Vec::new();
    let mut historico_forward: Vec<String> = Vec::new();
    let mut pagina_atual = String::from("inicio");

    historico_back.push(pagina_atual.clone());
    pagina_atual = String::from("google.com");

    historico_back.push(pagina_atual.clone());
    pagina_atual = String::from("youtube.com");

    println!("pagina atual: {}", pagina_atual);

    // voltar
    historico_forward.push(pagina_atual.clone());
    pagina_atual = historico_back.pop().unwrap();
    println!("apos voltar: {}", pagina_atual);

    // avancar
    historico_back.push(pagina_atual.clone());
    pagina_atual = historico_forward.pop().unwrap();
    println!("apos avancar: {}", pagina_atual);

    // complexidade: push e pop sao o(1)
}

// exercicio 7
pub fn ex7_desfazer_refazer() {
    let mut texto = String::new();
    let mut desfazer: Vec<String> = Vec::new();
    let mut refazer: Vec<String> = Vec::new();

    // digitar
    desfazer.push(texto.clone());
    texto.push_str("ola");
    println!("texto atual: {}", texto);

    desfazer.push(texto.clone());
    texto.push_str(" mundo");
    println!("texto atual: {}", texto);

    // desfazer
    refazer.push(texto.clone());
    texto = desfazer.pop().unwrap();
    println!("apos desfazer: {}", texto);

    // refazer
    desfazer.push(texto.clone());
    texto = refazer.pop().unwrap();
    println!("apos refazer: {}", texto);

    // complexidade: push e pop sao o(1)
}

// exercicio 8
pub fn ex8_simbolos_balanceados() {
    let expressoes = vec!["{[()]}", "([)]", "((("];

    for expressao in expressoes {
        let resultado = verificar_balanceamento(expressao);
        println!("{} -> {}", expressao, resultado);
    }
}

fn verificar_balanceamento(expressao: &str) -> bool {
    let mut pilha: Vec<char> = Vec::new();

    for c in expressao.chars() {
        if c == '(' || c == '[' || c == '{' {
            pilha.push(c);
        } else if c == ')' || c == ']' || c == '}' {
            if pilha.is_empty() {
                return false;
            }

            let topo = pilha.pop().unwrap();

            if (c == ')' && topo != '(')
                || (c == ']' && topo != '[')
                || (c == '}' && topo != '{')
            {
                return false;
            }
        }
    }

    // complexidade: o(n), percorre a expressao uma vez
    pilha.is_empty()
}

// exercicio 9
pub fn ex9_stack_min() {
    let mut pilha = StackMin::new();

    pilha.push(5);
    pilha.push(3);
    pilha.push(7);
    pilha.push(2);

    println!("menor valor: {:?}", pilha.min());

    pilha.pop();
    println!("menor valor apos pop: {:?}", pilha.min());
}

struct StackMin {
    valores: Vec<i32>,
    mins: Vec<i32>,
}

impl StackMin {
    fn new() -> Self {
        StackMin {
            valores: Vec::new(),
            mins: Vec::new(),
        }
    }

    fn push(&mut self, valor: i32) {
        self.valores.push(valor);

        if self.mins.is_empty() || valor <= *self.mins.last().unwrap() {
            self.mins.push(valor);
        }
    }

    fn pop(&mut self) -> Option<i32> {
        let valor = self.valores.pop();

        if let Some(v) = valor {
            if v == *self.mins.last().unwrap() {
                self.mins.pop();
            }
            return Some(v);
        }

        None
    }

    fn min(&self) -> Option<&i32> {
        self.mins.last()
    }
}