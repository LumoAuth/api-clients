# AdminTetherTokensCreateRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Name** | **string** |  | 
**ExpiresInDays** | Pointer to **int32** |  | [optional] [default to 30]
**MaxUses** | Pointer to **NullableInt32** | How many computers can enroll with it. null: no limit. | [optional] 

## Methods

### NewAdminTetherTokensCreateRequest

`func NewAdminTetherTokensCreateRequest(name string, ) *AdminTetherTokensCreateRequest`

NewAdminTetherTokensCreateRequest instantiates a new AdminTetherTokensCreateRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminTetherTokensCreateRequestWithDefaults

`func NewAdminTetherTokensCreateRequestWithDefaults() *AdminTetherTokensCreateRequest`

NewAdminTetherTokensCreateRequestWithDefaults instantiates a new AdminTetherTokensCreateRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetName

`func (o *AdminTetherTokensCreateRequest) GetName() string`

GetName returns the Name field if non-nil, zero value otherwise.

### GetNameOk

`func (o *AdminTetherTokensCreateRequest) GetNameOk() (*string, bool)`

GetNameOk returns a tuple with the Name field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetName

`func (o *AdminTetherTokensCreateRequest) SetName(v string)`

SetName sets Name field to given value.


### GetExpiresInDays

`func (o *AdminTetherTokensCreateRequest) GetExpiresInDays() int32`

GetExpiresInDays returns the ExpiresInDays field if non-nil, zero value otherwise.

### GetExpiresInDaysOk

`func (o *AdminTetherTokensCreateRequest) GetExpiresInDaysOk() (*int32, bool)`

GetExpiresInDaysOk returns a tuple with the ExpiresInDays field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetExpiresInDays

`func (o *AdminTetherTokensCreateRequest) SetExpiresInDays(v int32)`

SetExpiresInDays sets ExpiresInDays field to given value.

### HasExpiresInDays

`func (o *AdminTetherTokensCreateRequest) HasExpiresInDays() bool`

HasExpiresInDays returns a boolean if a field has been set.

### GetMaxUses

`func (o *AdminTetherTokensCreateRequest) GetMaxUses() int32`

GetMaxUses returns the MaxUses field if non-nil, zero value otherwise.

### GetMaxUsesOk

`func (o *AdminTetherTokensCreateRequest) GetMaxUsesOk() (*int32, bool)`

GetMaxUsesOk returns a tuple with the MaxUses field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMaxUses

`func (o *AdminTetherTokensCreateRequest) SetMaxUses(v int32)`

SetMaxUses sets MaxUses field to given value.

### HasMaxUses

`func (o *AdminTetherTokensCreateRequest) HasMaxUses() bool`

HasMaxUses returns a boolean if a field has been set.

### SetMaxUsesNil

`func (o *AdminTetherTokensCreateRequest) SetMaxUsesNil(b bool)`

 SetMaxUsesNil sets the value for MaxUses to be an explicit nil

### UnsetMaxUses
`func (o *AdminTetherTokensCreateRequest) UnsetMaxUses()`

UnsetMaxUses ensures that no value is present for MaxUses, not even an explicit nil

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


