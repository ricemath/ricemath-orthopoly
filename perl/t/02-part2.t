package main;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Orthopoly ();

is( scalar @Math::RiceMath::Orthopoly::EXPORT_OK, 46, '23 functions in both precisions' );
ok( Math::RiceMath::Orthopoly->can('chebyshev_t'), 'table installs functions' );
done_testing;
1;
