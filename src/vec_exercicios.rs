pub fn executar() {
    println!("exercicio 1:");
    ex1_inversao_vec();

    println!("\nexercicio 2:");
    ex2_contador_ocorrencias();

    println!("\nexercicio 3:");
    ex3_remover_pares();

    println!("\nexercicio 4:");
    ex4_mescla_ordenada();
}

// exercicio 1
pub fn ex1_inversao_vec() {
    let mut original = vec![1, 2, 3, 4, 5];
    let mut invertido = Vec::new();

    // tira do final e coloca no novo vetor
    while let Some(valor) = original.pop() {
        invertido.push(valor);
    }

    // complexidade: o(n), percorre todos os elementos uma vez
    println!("vetor invertido: {:?}", invertido);
}

// exercicio 2
pub fn ex2_contador_ocorrencias() {
    let frase = "banana";
    let vec_chars: Vec<char> = frase.chars().collect();

    let mut contagem: Vec<(char, i32)> = Vec::new();

    for c in &vec_chars {
        let mut encontrado = false;

        for item in &mut contagem {
            if item.0 == *c {
                item.1 += 1;
                encontrado = true;
                break;
            }
        }

        if !encontrado {
            contagem.push((*c, 1));
        }
    }

    // complexidade: o(n²) por causa do for dentro de outro for
    println!("contagem: {:?}", contagem);
}

// exercicio 3
pub fn ex3_remover_pares() {
    let original = vec![1, 2, 3, 4, 5, 6];
    let mut resultado = Vec::new();

    for num in &original {
        if num % 2 != 0 {
            resultado.push(*num);
        }
    }

    // complexidade: o(n), percorre todos os elementos uma vez
    println!("sem pares: {:?}", resultado);
}

// exercicio 4
pub fn ex4_mescla_ordenada() {
    let mut v1 = vec![1, 3, 5];
    let v2 = vec![2, 4, 6];
    // junta os dois vetores
    v1.extend(v2);

    // ordena
    v1.sort();

    // complexidade: o(n log n) por causa do sort
    println!("mescla ordenada: {:?}", v1);
}