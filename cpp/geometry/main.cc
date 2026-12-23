// The geometry checks: cross product, normalize, quaternions, 3×3 matrices and slerp with glm, cglm,
// Eigen and CMSIS-DSP, 32 calls each. The error is max |v − e| / scale in units of 2⁻²³ against
// the f64 answer.

#include "hilshare/run.h"

#include <Eigen/Dense>
#include <cglm/cglm.h>
#include <glm/glm.hpp>
#include <glm/gtc/quaternion.hpp>

#include "accuracy.h"
#include "arm_math.h"
#include "inputs.h"

static_assert(answer_size == 65);

namespace {

// The floats of 32 vectors, quaternions and matrices.
constexpr uint32_t vectors_length = 3 * call_count;
constexpr uint32_t quaternions_length = 4 * call_count;
constexpr uint32_t matrices_length = 9 * call_count;

constexpr uint32_t work_length = 2 * matrices_length;
constexpr uint32_t output_length = matrices_length;
float work[work_length];
float output[output_length];

// Up to three input arrays, which the setup copies back to back into work.
struct Inputs {
  const float* first = nullptr;
  uint32_t first_count = 0;
  const float* second = nullptr;
  uint32_t second_count = 0;
  const float* third = nullptr;
  uint32_t third_count = 0;
};

// Copies the arrays of `inputs` to the start of work, off the clock.
void load(const Inputs& inputs) {
  float* destination = work;
  for (uint32_t index = 0; index < inputs.first_count; index++) *destination++ = inputs.first[index];
  for (uint32_t index = 0; index < inputs.second_count; index++) *destination++ = inputs.second[index];
  for (uint32_t index = 0; index < inputs.third_count; index++) *destination++ = inputs.third[index];
}

// Times `call(index)` for each of the call_count input sets. Each call reads work and writes its
// outputs to output.
template <typename Call>
void geometry_check(Run& run, const char* name, const Inputs& inputs, const Task& task, Call call) {
  check_with_setup(
      run, name, guard_answer(task),
      [=] {
        load(inputs);
        return NoInput{};
      },
      [=](NoInput&) {
        for (uint32_t index = 0; index < call_count; index++) call(index);
        return float_answer(task, output, Layout::same);
      });
}

// The error of each call, max |v − e| over the call, divided by the scale of the call.
constexpr Task geometry_task(const double* expected, const double* scales, uint32_t values_per_call,
                             Metric metric = Metric::normwise) {
  return Task{.expected = expected,
              .scales = scales,
              .value_count = values_per_call * call_count,
              .values_per_call = values_per_call,
              .metric = metric,
              .guard = geometry_guard_epsilons};
}

constexpr Task empty_loop_task{.expected = empty_loop_expected, .value_count = 32, .values_per_call = 1,
                               .metric = Metric::ulp, .guard = empty_loop_guard_ulps};
constexpr Task cross_task = geometry_task(cross_expected, cross_scales, 3);
constexpr Task normalize_task = geometry_task(normalize_expected, normalize_scales, 3);
// q and −q are one rotation, so the error takes the better sign.
constexpr Task quaternion_product_task =
    geometry_task(quaternion_product_expected, quaternion_product_scales, 4, Metric::normwise_sign_free);
constexpr Task rotate_vector_task = geometry_task(rotate_vector_expected, rotate_vector_scales, 3);
constexpr Task quaternion_to_matrix_task = geometry_task(quaternion_to_matrix_expected, quaternion_to_matrix_scales, 9);
constexpr Task product_3x3_task = geometry_task(product_3x3_expected, product_3x3_scales, 9);
constexpr Task inverse_3x3_task = geometry_task(inverse_3x3_expected, inverse_3x3_scales, 9);
constexpr Task slerp_task = geometry_task(slerp_expected, slerp_scales, 4, Metric::normwise_sign_free);

constexpr Inputs cross_arrays{cross_left, vectors_length, cross_right, vectors_length};
constexpr Inputs normalize_arrays{normalize_inputs, vectors_length};
constexpr Inputs quaternion_product_arrays{quaternion_product_left, quaternions_length, quaternion_product_right,
                                           quaternions_length};
constexpr Inputs rotate_vector_arrays{rotate_vector_quaternions, quaternions_length, rotate_vector_vectors,
                                      vectors_length};
constexpr Inputs quaternion_to_matrix_arrays{quaternion_to_matrix_inputs, quaternions_length};
constexpr Inputs product_3x3_arrays{product_3x3_left, matrices_length, product_3x3_right, matrices_length};
constexpr Inputs inverse_3x3_arrays{inverse_3x3_inputs, matrices_length};
constexpr Inputs slerp_arrays{slerp_start, quaternions_length, slerp_end, quaternions_length, slerp_fractions,
                              call_count};

// The input sets in work: the first array at 0, the second after it, then the third.
const float* first_vector(uint32_t index) { return work + 3 * index; }
float* first_quaternion(uint32_t index) { return work + 4 * index; }
float* second_quaternion(uint32_t index) { return work + quaternions_length + 4 * index; }
float* first_matrix(uint32_t index) { return work + 9 * index; }
float* second_matrix(uint32_t index) { return work + matrices_length + 9 * index; }
float fraction(uint32_t index) { return work[2 * quaternions_length + index]; }

// glm: quat(w, x, y, z) stores x, y, z, w, and mat3 is column-major, so m[column][row].
glm::vec3 glm_vector(const float* vector) { return glm::vec3(vector[0], vector[1], vector[2]); }
glm::quat glm_quaternion(const float* quaternion) {
  return glm::quat(quaternion[0], quaternion[1], quaternion[2], quaternion[3]);
}
glm::mat3 glm_matrix(const float* matrix) {
  glm::mat3 result;
  for (int row = 0; row < 3; row++) {
    for (int column = 0; column < 3; column++) result[column][row] = matrix[3 * row + column];
  }
  return result;
}
void store(const glm::vec3& vector, float* destination) {
  destination[0] = vector.x;
  destination[1] = vector.y;
  destination[2] = vector.z;
}
void store(const glm::quat& quaternion, float* destination) {
  destination[0] = quaternion.w;
  destination[1] = quaternion.x;
  destination[2] = quaternion.y;
  destination[3] = quaternion.z;
}
void store(const glm::mat3& matrix, float* destination) {
  for (int row = 0; row < 3; row++) {
    for (int column = 0; column < 3; column++) destination[3 * row + column] = matrix[column][row];
  }
}

// cglm: a versor is x, y, z, w, and mat3 is column-major, so m[column][row]. A vec3 is x, y, z,
// so it points straight into work and output.
void cglm_quaternion(const float* quaternion, versor result) {
  result[0] = quaternion[1];
  result[1] = quaternion[2];
  result[2] = quaternion[3];
  result[3] = quaternion[0];
}
void store_cglm_quaternion(const versor quaternion, float* destination) {
  destination[0] = quaternion[3];
  destination[1] = quaternion[0];
  destination[2] = quaternion[1];
  destination[3] = quaternion[2];
}
void cglm_matrix(const float* matrix, mat3 result) {
  for (int row = 0; row < 3; row++) {
    for (int column = 0; column < 3; column++) result[column][row] = matrix[3 * row + column];
  }
}
void store_cglm_matrix(const mat3 matrix, float* destination) {
  for (int row = 0; row < 3; row++) {
    for (int column = 0; column < 3; column++) destination[3 * row + column] = matrix[column][row];
  }
}

// Eigen: Quaternionf(w, x, y, z), and row-major maps over work and output.
using EigenVector = Eigen::Map<const Eigen::Vector3f>;
using EigenOutputVector = Eigen::Map<Eigen::Vector3f>;
using EigenMatrix = Eigen::Map<const Eigen::Matrix<float, 3, 3, Eigen::RowMajor>>;
using EigenOutputMatrix = Eigen::Map<Eigen::Matrix<float, 3, 3, Eigen::RowMajor>>;
Eigen::Quaternionf eigen_quaternion(const float* quaternion) {
  return Eigen::Quaternionf(quaternion[0], quaternion[1], quaternion[2], quaternion[3]);
}
void store(const Eigen::Quaternionf& quaternion, float* destination) {
  destination[0] = quaternion.w();
  destination[1] = quaternion.x();
  destination[2] = quaternion.y();
  destination[3] = quaternion.z();
}

}  // namespace

int main() {
  Run run{};
  if (!start_run(run)) {
    return 0;
  }
  geometry_check(run, "empty_loop", Inputs{empty_loop_inputs, 32}, empty_loop_task,
                 [](uint32_t index) { output[index] = work[index]; });

  geometry_check(run, "cross_glm", cross_arrays, cross_task, [](uint32_t index) {
    glm::vec3 right = glm_vector(work + vectors_length + 3 * index);
    store(glm::cross(glm_vector(first_vector(index)), right), output + 3 * index);
  });
  geometry_check(run, "cross_cglm", cross_arrays, cross_task, [](uint32_t index) {
    glm_vec3_cross(work + 3 * index, work + vectors_length + 3 * index, output + 3 * index);
  });
  geometry_check(run, "cross_eigen", cross_arrays, cross_task, [](uint32_t index) {
    EigenVector right(work + vectors_length + 3 * index);
    EigenOutputVector(output + 3 * index) = EigenVector(first_vector(index)).cross(right);
  });

  geometry_check(run, "normalize_glm", normalize_arrays, normalize_task, [](uint32_t index) {
    store(glm::normalize(glm_vector(first_vector(index))), output + 3 * index);
  });
  geometry_check(run, "normalize_cglm", normalize_arrays, normalize_task, [](uint32_t index) {
    glm_vec3_copy(work + 3 * index, output + 3 * index);
    glm_vec3_normalize(output + 3 * index);
  });
  geometry_check(run, "normalize_eigen", normalize_arrays, normalize_task, [](uint32_t index) {
    EigenOutputVector(output + 3 * index) = EigenVector(first_vector(index)).normalized();
  });

  geometry_check(run, "quaternion_product_glm", quaternion_product_arrays, quaternion_product_task, [](uint32_t index) {
    store(glm_quaternion(first_quaternion(index)) * glm_quaternion(second_quaternion(index)), output + 4 * index);
  });
  geometry_check(run, "quaternion_product_cglm", quaternion_product_arrays, quaternion_product_task,
                 [](uint32_t index) {
                   versor left;
                   versor right;
                   versor product;
                   cglm_quaternion(first_quaternion(index), left);
                   cglm_quaternion(second_quaternion(index), right);
                   glm_quat_mul(left, right, product);
                   store_cglm_quaternion(product, output + 4 * index);
                 });
  geometry_check(run, "quaternion_product_eigen", quaternion_product_arrays, quaternion_product_task,
                 [](uint32_t index) {
                   store(eigen_quaternion(first_quaternion(index)) * eigen_quaternion(second_quaternion(index)),
                         output + 4 * index);
                 });
  geometry_check(run, "quaternion_product_cmsis_dsp", quaternion_product_arrays, quaternion_product_task,
                 [](uint32_t index) {
                   arm_quaternion_product_single_f32(first_quaternion(index), second_quaternion(index),
                                                     output + 4 * index);
                 });

  geometry_check(run, "rotate_vector_glm", rotate_vector_arrays, rotate_vector_task, [](uint32_t index) {
    store(glm_quaternion(first_quaternion(index)) * glm_vector(work + quaternions_length + 3 * index),
          output + 3 * index);
  });
  geometry_check(run, "rotate_vector_cglm", rotate_vector_arrays, rotate_vector_task, [](uint32_t index) {
    versor quaternion;
    cglm_quaternion(first_quaternion(index), quaternion);
    glm_quat_rotatev(quaternion, work + quaternions_length + 3 * index, output + 3 * index);
  });
  geometry_check(run, "rotate_vector_eigen", rotate_vector_arrays, rotate_vector_task, [](uint32_t index) {
    EigenOutputVector(output + 3 * index) =
        eigen_quaternion(first_quaternion(index)) * EigenVector(work + quaternions_length + 3 * index);
  });

  geometry_check(run, "quaternion_to_matrix_glm", quaternion_to_matrix_arrays, quaternion_to_matrix_task,
                 [](uint32_t index) {
                   store(glm::mat3_cast(glm_quaternion(first_quaternion(index))), output + 9 * index);
                 });
  geometry_check(run, "quaternion_to_matrix_cglm", quaternion_to_matrix_arrays, quaternion_to_matrix_task,
                 [](uint32_t index) {
                   versor quaternion;
                   mat3 matrix;
                   cglm_quaternion(first_quaternion(index), quaternion);
                   glm_quat_mat3(quaternion, matrix);
                   store_cglm_matrix(matrix, output + 9 * index);
                 });
  geometry_check(run, "quaternion_to_matrix_eigen", quaternion_to_matrix_arrays, quaternion_to_matrix_task,
                 [](uint32_t index) {
                   EigenOutputMatrix(output + 9 * index) = eigen_quaternion(first_quaternion(index)).toRotationMatrix();
                 });
  geometry_check(run, "quaternion_to_matrix_cmsis_dsp", quaternion_to_matrix_arrays, quaternion_to_matrix_task,
                 [](uint32_t index) { arm_quaternion2rotation_f32(first_quaternion(index), output + 9 * index, 1); });

  geometry_check(run, "product_3x3_glm", product_3x3_arrays, product_3x3_task, [](uint32_t index) {
    store(glm_matrix(first_matrix(index)) * glm_matrix(second_matrix(index)), output + 9 * index);
  });
  geometry_check(run, "product_3x3_cglm", product_3x3_arrays, product_3x3_task, [](uint32_t index) {
    mat3 left;
    mat3 right;
    mat3 product;
    cglm_matrix(first_matrix(index), left);
    cglm_matrix(second_matrix(index), right);
    glm_mat3_mul(left, right, product);
    store_cglm_matrix(product, output + 9 * index);
  });
  geometry_check(run, "product_3x3_eigen", product_3x3_arrays, product_3x3_task, [](uint32_t index) {
    EigenOutputMatrix(output + 9 * index) = EigenMatrix(first_matrix(index)) * EigenMatrix(second_matrix(index));
  });
  geometry_check(run, "product_3x3_cmsis_dsp", product_3x3_arrays, product_3x3_task, [](uint32_t index) {
    arm_matrix_instance_f32 left;
    arm_matrix_instance_f32 right;
    arm_matrix_instance_f32 product;
    arm_mat_init_f32(&left, 3, 3, first_matrix(index));
    arm_mat_init_f32(&right, 3, 3, second_matrix(index));
    arm_mat_init_f32(&product, 3, 3, output + 9 * index);
    arm_mat_mult_f32(&left, &right, &product);
  });

  geometry_check(run, "inverse_3x3_glm", inverse_3x3_arrays, inverse_3x3_task, [](uint32_t index) {
    store(glm::inverse(glm_matrix(first_matrix(index))), output + 9 * index);
  });
  geometry_check(run, "inverse_3x3_cglm", inverse_3x3_arrays, inverse_3x3_task, [](uint32_t index) {
    mat3 matrix;
    mat3 inverse;
    cglm_matrix(first_matrix(index), matrix);
    glm_mat3_inv(matrix, inverse);
    store_cglm_matrix(inverse, output + 9 * index);
  });
  geometry_check(run, "inverse_3x3_eigen", inverse_3x3_arrays, inverse_3x3_task, [](uint32_t index) {
    EigenOutputMatrix(output + 9 * index) = EigenMatrix(first_matrix(index)).inverse();
  });
  // arm_mat_inverse_f32 overwrites its source in work, and the setup refills work before each run.
  geometry_check(run, "inverse_3x3_cmsis_dsp", inverse_3x3_arrays, inverse_3x3_task, [](uint32_t index) {
    arm_matrix_instance_f32 matrix;
    arm_matrix_instance_f32 inverse;
    arm_mat_init_f32(&matrix, 3, 3, first_matrix(index));
    arm_mat_init_f32(&inverse, 3, 3, output + 9 * index);
    if (arm_mat_inverse_f32(&matrix, &inverse) != ARM_MATH_SUCCESS) {
      // A singular matrix: NaN fails the check.
      for (uint32_t entry = 0; entry < 9; entry++) output[9 * index + entry] = NAN;
    }
  });

  geometry_check(run, "slerp_glm", slerp_arrays, slerp_task, [](uint32_t index) {
    glm::quat end = glm_quaternion(second_quaternion(index));
    store(glm::slerp(glm_quaternion(first_quaternion(index)), end, fraction(index)), output + 4 * index);
  });
  geometry_check(run, "slerp_cglm", slerp_arrays, slerp_task, [](uint32_t index) {
    versor start;
    versor end;
    versor result;
    cglm_quaternion(first_quaternion(index), start);
    cglm_quaternion(second_quaternion(index), end);
    glm_quat_slerp(start, end, fraction(index), result);
    store_cglm_quaternion(result, output + 4 * index);
  });
  geometry_check(run, "slerp_eigen", slerp_arrays, slerp_task, [](uint32_t index) {
    store(eigen_quaternion(first_quaternion(index)).slerp(fraction(index), eigen_quaternion(second_quaternion(index))),
          output + 4 * index);
  });
  finish_run(run);
  return 0;
}
