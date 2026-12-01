# 第 049 章：PhantomData——类型级所有权与借用标记

## 学习目标

- 解释 PhantomData<T> 为什么是零大小的类型标记。
- 理解它如何表达类型参数的逻辑关系，并影响 drop check、变异性和 auto traits。
- 区分“拥有 T”“借用 T”和“仅在类型层面提及 T”。
- 正确选择 PhantomData<T>、PhantomData<&'a T>、PhantomData<*mut T> 与函数指针形式。
- 理解裸指针容器必须维护的初始化、析构和释放不变量。

## 1. 为什么需要 PhantomData

考虑一个用裸指针保存 T 的自定义容器：

```rust
use std::ptr::NonNull;

struct MyOwner<T> {
    ptr: NonNull<T>,
}
```

类型参数 T 只出现在结构体字段的裸指针中时，编译器可以知道指针的目标类型，但它不能仅凭这个指针推断容器是否在逻辑上拥有 T、是否借用了 T，或是否只是在类型层面关联 T。

PhantomData<T> 是一个零大小标记字段。它不会在运行时存储 T，也不会自动分配或释放内存；它向类型系统表达容器与 T 之间的逻辑关系。

## 2. PhantomData 的主要影响

PhantomData 可能影响三个方面：

1. **Drop check（析构检查）**：编译器在分析析构函数时，是否应当把 T 视为该类型逻辑上持有或依赖的值。
2. **变异性（variance）**：类型参数的生命周期或子类型关系如何传递到外层类型。
3. **自动 trait**：Send、Sync 等 auto trait 是否受 T 或标记类型的属性影响。

它本身不负责实现这些行为，也不能替代正确的内存管理。

## 3. 常见标记形式

| 标记形式 | 变异性 | 类型关系表达 | auto trait 影响 |
|---|---|---|---|
| PhantomData<T> | 对 T 协变 | 逻辑上拥有 T | 受 T 的 Send/Sync 属性影响 |
| PhantomData<&'a T> | 对 'a、T 协变 | 借用 &'a T | 受引用目标的线程属性约束 |
| PhantomData<&'a mut T> | 对 'a 协变、对 T 不变 | 独占借用 &'a mut T | 受引用目标的线程属性约束 |
| PhantomData<*const T> | 对 T 协变 | 原始只读指针关系 | 原始指针本身不是 Send/Sync |
| PhantomData<*mut T> | 对 T 不变 | 原始可变指针关系 | 原始指针本身不是 Send/Sync |
| PhantomData<fn(T)> | 对 T 逆变 | 函数参数位置，不表示拥有 T | 函数指针不把 T 的 Send/Sync 约束传递给外层 |
| PhantomData<fn() -> T> | 对 T 协变 | 函数返回位置，不表示拥有 T | 函数指针不把 T 的 Send/Sync 约束传递给外层 |

“协变、逆变、不变”是类型关系规则，不是运行时读写权限。特别是，不能仅凭某种 PhantomData 形式就断言整个容器的内存安全。

## 4. 逻辑拥有 T 的容器

如果一个类型通过裸指针管理 T 的存储，并负责销毁其中的 T，常见标记是 PhantomData<T>：

```rust
use std::marker::PhantomData;
use std::ptr::NonNull;

struct MyOwner<T> {
    ptr: NonNull<T>,
    _owns: PhantomData<T>,
}
```

这里 PhantomData<T> 告诉编译器：MyOwner<T> 在类型层面表现为拥有 T。它会参与 drop check 和 auto trait 推导。

但这个标记不会自动：
- 初始化 ptr 指向的内存；
- 保证 ptr 非空、对齐或仍然有效；
- 调用 T 的析构函数；
- 释放分配；
- 证明 Send 或 Sync 实现安全。

这些仍然是容器实现必须维护的责任。

## 5. 一个可检查的 MyVec<T> 析构示例

下面给出一个刻意简化的固定容量容器。它从 Box<[T]> 接管一段已初始化的连续存储，支持读取切片和 pop；不支持增长容量，因此不是标准库 Vec 的替代品。示例的目的，是展示 PhantomData<T> 与元素析构、内存释放之间的关系。

```rust
use std::alloc::{dealloc, Layout};
use std::marker::PhantomData;
use std::mem;
use std::ptr::{self, NonNull};

struct MyVec<T> {
    ptr: NonNull<T>,
    len: usize,
    cap: usize,
    _owns: PhantomData<T>,
}

impl<T> MyVec<T> {
    fn from_boxed_slice(values: Box<[T]>) -> Self {
        let len = values.len();
        let raw_slice = Box::into_raw(values);
        let raw_data = raw_slice as *mut T;

        // Box<[T]> 提供有效的切片分配；即使长度为 0，
        // 它的 data pointer 也满足零长度切片所需的对齐要求。
        let ptr = unsafe { NonNull::new_unchecked(raw_data) };

        Self {
            ptr,
            len,
            cap: len,
            _owns: PhantomData,
        }
    }

    fn as_slice(&self) -> &[T] {
        // Safety: ptr 指向至少 len 个连续、已初始化的 T；
        // MyVec 独占这段分配，且借用生命周期不超过 &self。
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }

    fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }

        self.len -= 1;

        // Safety: 原来 [0, old_len) 都已初始化；
        // len 减一后，原来的最后一个元素仍已初始化且由本次 read 移出。
        Some(unsafe { self.ptr.as_ptr().add(self.len).read() })
    }
}

impl<T> Drop for MyVec<T> {
    fn drop(&mut self) {
        // 只销毁仍然初始化、仍由容器拥有的前 len 个元素。
        // pop 已经移出的元素不再属于容器，不能重复 drop。
        unsafe {
            let initialized =
                ptr::slice_from_raw_parts_mut(self.ptr.as_ptr(), self.len);
            ptr::drop_in_place(initialized);
        }

        // Box<[T]> 的原始分配大小对应 cap 个 T。
        // 对 ZST 或零容量分配，不需要调用 dealloc。
        if mem::size_of::<T>() != 0 && self.cap != 0 {
            let layout = Layout::array::<T>(self.cap)
                .expect("original boxed slice layout must be valid");
            unsafe {
                dealloc(self.ptr.as_ptr().cast(), layout);
            }
        }
    }
}

fn main() {
    let boxed: Box<[String]> = vec![
        String::from("first"),
        String::from("second"),
        String::from("third"),
    ]
    .into_boxed_slice();

    let mut values = MyVec::from_boxed_slice(boxed);

    println!("{:?}", values.as_slice());
    assert_eq!(values.pop().as_deref(), Some("third"));
    println!("{:?}", values.as_slice());
} 
```

这个示例的核心不变量：

- ptr 指向一段由容器独占管理的分配，并满足 T 的对齐要求。
- [0, len) 中的每个元素都已初始化且由容器拥有。
- [len, cap) 不包含由容器拥有的已初始化元素；pop 通过 read 将最后一个值的所有权移出。
- Drop 只销毁仍初始化的 len 个元素。
- 非零大小类型的原始分配按 cap 对应的 Layout 释放；零大小类型不需要实际释放分配。
- PhantomData<T> 表达逻辑拥有关系，但不替代上述不变量。

真实容器还必须处理分配增长、容量溢出、异常路径、迭代器、切片借用和析构期间 panic 等问题。不要把这个教学示例直接当成生产级 Vec 实现。

## 6. 变异性示意

假设 T 是带生命周期的引用类型。外层容器是否允许把较长生命周期的类型替换为较短生命周期的类型，取决于它如何使用 T。

```rust
use std::marker::PhantomData;

struct Covariant<'a> {
    marker: PhantomData<&'a str>,
}

struct Invariant<'a> {
    marker: PhantomData<&'a mut str>,
}

struct Contravariant<F> {
    marker: PhantomData<fn(F)>,
}
```

- 共享引用 &’a T 对生命周期和 T 协变。
- 可变引用 &’a mut T 对生命周期协变，但对 T 不变。
- 函数参数位置对参数类型逆变。

变异性会影响 API 是否允许安全地缩短或替换生命周期关系。设计包含裸指针或自定义引用语义的容器时，必须根据实际读写能力选择标记，不能为了让代码编译就随意更换。

## 7. PhantomData 与 Send / Sync

PhantomData<T> 会把 T 的 auto trait 属性纳入外层类型的自动推导。若容器逻辑上拥有 T，这通常正是需要的：容器不能在 T 本身不适合跨线程转移时，错误地变成 Send。

但 PhantomData<*mut T> 中的原始指针类型本身不是 Send/Sync，因此会让包含该标记的类型默认不满足 Send/Sync。它并不等价于“只影响变异性”。

如果容器要手动实现 unsafe impl Send 或 Sync，必须独立证明其指针访问、所有权、别名和析构规则满足线程安全要求。PhantomData 不是安全证明。

## 8. 常见误区

- **误区：PhantomData 会在运行时存储 T。** 它是零大小标记，不存储实际 T。
- **误区：添加 PhantomData<T> 就自动实现了正确析构。** 它只影响类型检查；Drop 仍要正确销毁元素并释放分配。
- **误区：PhantomData<*mut T> 只改变变异性。** 原始指针的 auto trait 属性也会影响外层类型。
- **误区：所有裸指针容器都应该使用 PhantomData<T>。** 应先明确容器究竟拥有、借用还是仅关联 T。
- **误区：PhantomData 能让自引用结构体固定地址。** 固定地址是 Pin/!Unpin 相关机制，不是 PhantomData 的职责。

## 9. 练习

### 练习 1：观察零大小
使用 size_of::<PhantomData<String>>() 验证 PhantomData 不占用运行时存储空间。说明零大小不代表它对类型检查没有影响。

### 练习 2：拥有关系
阅读 MyOwner<T> 的定义，解释为什么逻辑拥有 T 的容器通常需要 PhantomData<T>。

### 练习 3：析构计数
定义一个在 Drop 中增加计数的类型，将多个值放入教学 MyVec，调用 pop 移出一个值，再销毁容器。验证每个仍由容器拥有的值只被析构一次。

### 练习 4：选择标记
分别为“逻辑拥有 T”“借用 &'a T”“通过函数参数使用 T”三个场景选择 PhantomData 形式，并解释选择依据。

### 练习 5：变异性
比较 PhantomData<&'a T>、PhantomData<&'a mut T> 和 PhantomData<fn(T)> 对生命周期或类型参数的变异性影响。

## 小结

- PhantomData 是零大小的类型级标记，不存储 T。
- 它可表达逻辑拥有或借用关系，并影响 drop check、变异性和 auto traits。
- PhantomData<T> 常用于逻辑拥有 T 的裸指针容器，但不会自动管理内存。
- 容器必须准确维护初始化范围、所有权转移、元素析构和分配释放。
- 不同 PhantomData 形式具有不同变异性和 auto trait 效果，不能随意替换。
- PhantomData 不等于 Pin，也不能单独证明 unsafe 实现安全。

## 参考

- [Rust 标准库：PhantomData](https://doc.rust-lang.org/std/marker/struct.PhantomData.html)
- [The Rustonomicon：PhantomData](https://doc.rust-lang.org/nomicon/phantom-data.html)
- [The Rustonomicon：Subtyping and Variance](https://doc.rust-lang.org/nomicon/subtyping.html)
