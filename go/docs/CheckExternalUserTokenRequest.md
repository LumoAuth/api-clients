# CheckExternalUserTokenRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Token** | **string** | The token that your identity provider issued. | 
**RegistrationId** | Pointer to **NullableInt32** | The registration to check against. Without it the registration is found by the iss claim of the token. | [optional] 

## Methods

### NewCheckExternalUserTokenRequest

`func NewCheckExternalUserTokenRequest(token string, ) *CheckExternalUserTokenRequest`

NewCheckExternalUserTokenRequest instantiates a new CheckExternalUserTokenRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewCheckExternalUserTokenRequestWithDefaults

`func NewCheckExternalUserTokenRequestWithDefaults() *CheckExternalUserTokenRequest`

NewCheckExternalUserTokenRequestWithDefaults instantiates a new CheckExternalUserTokenRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetToken

`func (o *CheckExternalUserTokenRequest) GetToken() string`

GetToken returns the Token field if non-nil, zero value otherwise.

### GetTokenOk

`func (o *CheckExternalUserTokenRequest) GetTokenOk() (*string, bool)`

GetTokenOk returns a tuple with the Token field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetToken

`func (o *CheckExternalUserTokenRequest) SetToken(v string)`

SetToken sets Token field to given value.


### GetRegistrationId

`func (o *CheckExternalUserTokenRequest) GetRegistrationId() int32`

GetRegistrationId returns the RegistrationId field if non-nil, zero value otherwise.

### GetRegistrationIdOk

`func (o *CheckExternalUserTokenRequest) GetRegistrationIdOk() (*int32, bool)`

GetRegistrationIdOk returns a tuple with the RegistrationId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRegistrationId

`func (o *CheckExternalUserTokenRequest) SetRegistrationId(v int32)`

SetRegistrationId sets RegistrationId field to given value.

### HasRegistrationId

`func (o *CheckExternalUserTokenRequest) HasRegistrationId() bool`

HasRegistrationId returns a boolean if a field has been set.

### SetRegistrationIdNil

`func (o *CheckExternalUserTokenRequest) SetRegistrationIdNil(b bool)`

 SetRegistrationIdNil sets the value for RegistrationId to be an explicit nil

### UnsetRegistrationId
`func (o *CheckExternalUserTokenRequest) UnsetRegistrationId()`

UnsetRegistrationId ensures that no value is present for RegistrationId, not even an explicit nil

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


