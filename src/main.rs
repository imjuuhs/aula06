mod vec_exercicios;
mod pilha_exercicios;
mod fila_exercicios;
mod deque_exercicios;
mod analise;

fn main() {
    println!("grupo 1 - vec e operacoes basicas");
    vec_exercicios::executar();

    println!("\ngrupo 2 - pilha");
    pilha_exercicios::executar();

    println!("\ngrupo 3 - fila");
    fila_exercicios::executar();

    println!("\ngrupo 4 - deque");
    deque_exercicios::executar();

    println!("\ngrupo 5 - reflexao e analise");
    analise::executar();
}