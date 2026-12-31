package main;

use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Orthopoly ();

my @names = qw(
    assoc_legendre_p assoc_legendre_p_all assoc_legendre_p_orthonormal
    assoc_legendre_p_orthonormal_all assoc_legendre_p_orthonormal_with_dtheta
    assoc_legendre_p_schmidt assoc_legendre_p_schmidt_all
    assoc_legendre_p_schmidt_with_dtheta assoc_legendre_p_with_dtheta
    complex_spherical_harmonic family_check family_is_symmetric family_support
    max_order real_spherical_harmonic zernike zernike_fit zernike_fit_work_len
    zernike_nm_to_noll zernike_nm_to_osa zernike_noll_to_nm zernike_osa_to_nm
    zernike_radial zernike_radial_with_derivative zernike_rms zernike_rms_total
    zernike_wavefront zernike_wavefront_with_gradient zernike_with_gradient
);
for my $name (@names) {
    ok( Math::RiceMath::Orthopoly->can($name), "$name is public" );
}
done_testing;
1;
