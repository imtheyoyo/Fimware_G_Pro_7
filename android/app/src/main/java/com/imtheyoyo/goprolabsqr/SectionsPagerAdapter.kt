package com.imtheyoyo.goprolabsqr

import androidx.fragment.app.Fragment
import androidx.fragment.app.FragmentActivity
import androidx.viewpager2.adapter.FragmentStateAdapter

/**
 * Adapter ViewPager2 — 3 onglets : Payload, Catalogue, Presets.
 */
class SectionsPagerAdapter(activity: FragmentActivity) : FragmentStateAdapter(activity) {

    override fun getItemCount(): Int = 3

    override fun createFragment(position: Int): Fragment {
        return when (position) {
            0 -> PayloadFragment()
            1 -> CatalogFragment()
            2 -> PresetsFragment()
            else -> throw IllegalStateException("Position inattendue : $position")
        }
    }
}
