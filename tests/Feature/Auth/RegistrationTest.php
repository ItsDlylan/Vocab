<?php

namespace Tests\Feature\Auth;

use App\Models\User;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

class RegistrationTest extends TestCase
{
    use RefreshDatabase;

    public function test_registration_screen_can_be_rendered()
    {
        $response = $this->get('/register');

        $response->assertStatus(200);
    }

    public function test_new_users_can_register()
    {
        $response = $this->post('/register', [
            'name' => 'Test User',
            'email' => 'test@example.com',
            'password' => 'password',
            'password_confirmation' => 'password',
        ]);

        $this->assertAuthenticated();
        $response->assertRedirect(route('today', absolute: false));
    }

    public function test_the_first_account_gets_the_starter_deck_and_closes_sign_up()
    {
        $details = ['name' => 'A', 'email' => 'a@example.com', 'password' => 'password', 'password_confirmation' => 'password'];
        $this->post('/register', $details);
        $this->assertGreaterThan(20, User::sole()->terms()->count());

        $this->post('/logout');
        $this->get('/register')->assertRedirect('/login');
        $this->post('/register', [...$details, 'email' => 'b@example.com'])->assertForbidden();
        $this->assertSame(1, User::count());
    }
}
