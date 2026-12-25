# ActionRecordKeysResponseKeysItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Kty** | **string** |  | 
**Kid** | **string** |  | 
**Use** | Pointer to **string** |  | [optional] 
**Alg** | **string** |  | 
**LumoKeyStatus** | Pointer to **string** | active: signs now. rotated: replaced, still trusted for the records it signed. revoked: an administrator revoked it; treat its records with care. removed: the signing key was deleted. | [optional] 

## Methods

### NewActionRecordKeysResponseKeysItem

`func NewActionRecordKeysResponseKeysItem(kty string, kid string, alg string, ) *ActionRecordKeysResponseKeysItem`

NewActionRecordKeysResponseKeysItem instantiates a new ActionRecordKeysResponseKeysItem object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewActionRecordKeysResponseKeysItemWithDefaults

`func NewActionRecordKeysResponseKeysItemWithDefaults() *ActionRecordKeysResponseKeysItem`

NewActionRecordKeysResponseKeysItemWithDefaults instantiates a new ActionRecordKeysResponseKeysItem object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetKty

`func (o *ActionRecordKeysResponseKeysItem) GetKty() string`

GetKty returns the Kty field if non-nil, zero value otherwise.

### GetKtyOk

`func (o *ActionRecordKeysResponseKeysItem) GetKtyOk() (*string, bool)`

GetKtyOk returns a tuple with the Kty field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetKty

`func (o *ActionRecordKeysResponseKeysItem) SetKty(v string)`

SetKty sets Kty field to given value.


### GetKid

`func (o *ActionRecordKeysResponseKeysItem) GetKid() string`

GetKid returns the Kid field if non-nil, zero value otherwise.

### GetKidOk

`func (o *ActionRecordKeysResponseKeysItem) GetKidOk() (*string, bool)`

GetKidOk returns a tuple with the Kid field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetKid

`func (o *ActionRecordKeysResponseKeysItem) SetKid(v string)`

SetKid sets Kid field to given value.


### GetUse

`func (o *ActionRecordKeysResponseKeysItem) GetUse() string`

GetUse returns the Use field if non-nil, zero value otherwise.

### GetUseOk

`func (o *ActionRecordKeysResponseKeysItem) GetUseOk() (*string, bool)`

GetUseOk returns a tuple with the Use field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetUse

`func (o *ActionRecordKeysResponseKeysItem) SetUse(v string)`

SetUse sets Use field to given value.

### HasUse

`func (o *ActionRecordKeysResponseKeysItem) HasUse() bool`

HasUse returns a boolean if a field has been set.

### GetAlg

`func (o *ActionRecordKeysResponseKeysItem) GetAlg() string`

GetAlg returns the Alg field if non-nil, zero value otherwise.

### GetAlgOk

`func (o *ActionRecordKeysResponseKeysItem) GetAlgOk() (*string, bool)`

GetAlgOk returns a tuple with the Alg field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAlg

`func (o *ActionRecordKeysResponseKeysItem) SetAlg(v string)`

SetAlg sets Alg field to given value.


### GetLumoKeyStatus

`func (o *ActionRecordKeysResponseKeysItem) GetLumoKeyStatus() string`

GetLumoKeyStatus returns the LumoKeyStatus field if non-nil, zero value otherwise.

### GetLumoKeyStatusOk

`func (o *ActionRecordKeysResponseKeysItem) GetLumoKeyStatusOk() (*string, bool)`

GetLumoKeyStatusOk returns a tuple with the LumoKeyStatus field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetLumoKeyStatus

`func (o *ActionRecordKeysResponseKeysItem) SetLumoKeyStatus(v string)`

SetLumoKeyStatus sets LumoKeyStatus field to given value.

### HasLumoKeyStatus

`func (o *ActionRecordKeysResponseKeysItem) HasLumoKeyStatus() bool`

HasLumoKeyStatus returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


